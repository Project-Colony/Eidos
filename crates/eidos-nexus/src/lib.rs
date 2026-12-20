//! Nexus Mods integration, mirroring Mod Organizer 2's client behaviour
//! (`nxmaccessmanager.cpp` + `nexusinterface.cpp` + `downloadmanager.cpp`):
//!
//! - **Auth**: an OAuth access token as `Authorization: Bearer`, and nothing
//!   else. Validated via `users/validate`; like MO2, no `.json` suffix on
//!   requests. Signing in needs a `client_id` registered with Nexus (see
//!   [`oauth`]).
//!
//!   Personal API keys are NOT supported, deliberately and not as a fallback.
//!   Nexus's API team requires their complete removal before issuing a
//!   `client_id`: the personal key is documented on their side as being for
//!   testing and personal use, not for a distributed application. Eidos
//!   therefore has no Nexus access at all until a `client_id` is issued, which
//!   is the intended state rather than an oversight.
//! - **`nxm://` links** (the site's "Mod Manager Download" button):
//!   `nxm://<game>/mods/<id>/files/<file_id>?key=..&expires=..&user_id=..` -
//!   non-premium downloads REQUIRE that key/expires pair forwarded to the
//!   `download_link` endpoint (MO2 `NXMUrl` + `addNXMDownload`).
//! - **`.meta` sidecar**: each download gets `<archive>.meta` in MO2's exact
//!   key set (gameName/modID/fileID/url/version/...), which `eidos-install`
//!   already reads to seed the installed mod's `meta.ini`.
//! - **Adult content** is gated INSIDE this crate, in
//!   [`RemoteMod::from_payload`], and nowhere else. A mod the account may not be
//!   shown has its descriptive fields blanked before the struct is built, so the
//!   text never crosses the crate boundary and no display site can leak it by
//!   forgetting to check. **Any field added to [`RemoteMod`] that comes from the
//!   `games/{game}/mods/{id}` payload must be redacted there too** - there is no
//!   second gate downstream to catch it. Fetching a file or a download link
//!   requires the [`ModGate`] that lookup mints, so the ordering is enforced by
//!   the compiler rather than by convention.
//! - **The request budget** is enforced BEFORE a request is sent, not after
//!   Nexus refuses one: [`Nexus::get`] and `send_form` both start with a
//!   pre-flight check, so an exhausted account stops the whole client rather
//!   than each loop that remembered to look. See [`RATE_LIMITED`].

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const API_BASE: &str = "https://api.nexusmods.com/v1";

/// The API host, and the only place a request may carry the account's token.
const API_HOST: &str = "api.nexusmods.com";

/// Turn a payload-supplied link into a Nexus API URL, or refuse it.
///
/// A relative path is prefixed. An absolute URL is accepted only when it is
/// `https` on the API host - anything else would send the OAuth bearer token to
/// a host the payload picked.
fn api_url(link: &str) -> Option<String> {
    let link = link.trim();
    if link.is_empty() {
        return None;
    }
    if !link.contains("://") {
        // `//host/path` is protocol-relative: some parsers read the authority
        // out of it, so it is not a path however this one would prefix it.
        if link.starts_with("//") {
            return None;
        }
        return Some(format!(
            "https://{API_HOST}{}{link}",
            if link.starts_with('/') { "" } else { "/" }
        ));
    }
    let rest = link.strip_prefix("https://")?;
    // Everything up to the first `/`, `?` or `#` is the authority. Userinfo
    // (`user@host`) would otherwise let `https://api.nexusmods.com@evil/` pass.
    let authority = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if authority.contains('@') {
        return None;
    }
    let host = authority.split(':').next().unwrap_or_default();
    (host == API_HOST).then(|| link.to_string())
}

mod account;
pub mod collections;
mod files;
pub mod oauth;
mod page;
pub mod release;
mod requirements;
pub use account::{sync_account_flags, AccountFlags};
pub use files::*;
pub use page::{plain_text, ModPage};
pub use requirements::{Requirement, Requirements};

/// A parsed `nxm://` mod-file link (MO2's `NXMUrl`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NxmUrl {
    /// The Nexus game domain from the URL host, e.g. `skyrimspecialedition`.
    pub game: String,
    pub mod_id: u64,
    pub file_id: u64,
    /// Per-user download key (present on non-premium "Mod Manager Download").
    pub key: Option<String>,
    pub expires: Option<u64>,
    pub user_id: Option<u64>,
}

impl NxmUrl {
    /// Parse `nxm://game/mods/<id>/files/<fid>?key=..&expires=..`. Collection
    /// links (`/collections/...`, the v2 GraphQL API) are not supported yet.
    pub fn parse(url: &str) -> Result<NxmUrl, String> {
        let rest = url
            .strip_prefix("nxm://")
            .ok_or_else(|| format!("not an nxm:// link: {url}"))?;
        let (path, query) = match rest.split_once('?') {
            Some((p, q)) => (p, Some(q)),
            None => (rest, None),
        };
        let segs: Vec<&str> = path.trim_end_matches('/').split('/').collect();
        if segs.len() >= 2 && segs[1].eq_ignore_ascii_case("collections") {
            // Not a mod file. Callers that want one still get an error here;
            // `NxmLink::parse` is what routes a collection to the right place.
            return Err("that is a collection link, not a mod file".to_string());
        }
        // game / mods / <id> / files / <fid>
        if segs.len() != 5
            || !segs[1].eq_ignore_ascii_case("mods")
            || !segs[3].eq_ignore_ascii_case("files")
        {
            return Err(format!("unrecognized nxm link shape: {url}"));
        }
        let mod_id: u64 = segs[2]
            .parse()
            .map_err(|_| format!("bad mod id in {url}"))?;
        let file_id: u64 = segs[4]
            .parse()
            .map_err(|_| format!("bad file id in {url}"))?;

        let (mut key, mut expires, mut user_id) = (None, None, None);
        if let Some(q) = query {
            for pair in q.split('&') {
                let Some((k, v)) = pair.split_once('=') else {
                    continue;
                };
                match k {
                    "key" if !v.is_empty() => key = Some(v.to_string()),
                    "expires" => expires = v.parse().ok(),
                    "user_id" => user_id = v.parse().ok(),
                    _ => {}
                }
            }
        }
        Ok(NxmUrl {
            game: segs[0].to_ascii_lowercase(),
            mod_id,
            file_id,
            key,
            expires,
            user_id,
        })
    }
}

/// A `nxm://<game>/collections/<slug>/revisions/<n|latest>` link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NxmCollection {
    /// The Nexus game domain from the URL host, e.g. `skyrimspecialedition`.
    pub game: String,
    /// The collection's slug - six alphanumerics in every observed link, but no
    /// grammar is published, so the length is not pinned.
    pub slug: String,
    /// The revision number, or `None` for `latest`. `None` is not an absence:
    /// it is what the API's `revision: null` means, and it dominates the links
    /// the site actually emits.
    pub revision: Option<u32>,
}

/// What an `nxm://` link points at.
///
/// Two shapes with the same skeleton - `<noun>/<id>/<noun>/<id>` - and entirely
/// different destinations, so the handler dispatches on this rather than on a
/// failed parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NxmLink {
    Mod(NxmUrl),
    Collection(NxmCollection),
}

impl NxmLink {
    /// Parse either shape.
    ///
    /// The collection grammar is `nxm://<domain>/collections/<slug>/revisions/<n|latest>`,
    /// taken from Vortex's own regex (`/\/collections\/(\w+)\/revisions\/(\d+|latest)/i`)
    /// because no grammar is published and Vortex is what the site's buttons
    /// actually feed.
    ///
    /// `latest` is accepted deliberately. Two other third-party clients reject
    /// it, and they are wrong to: it is what the majority of real links carry,
    /// and the API expresses it as `revision: null` rather than as a number.
    pub fn parse(url: &str) -> Result<NxmLink, String> {
        let rest = url
            .strip_prefix("nxm://")
            .ok_or_else(|| format!("not an nxm:// link: {url}"))?;
        let path = rest.split_once('?').map_or(rest, |(p, _)| p);
        let segs: Vec<&str> = path.trim_end_matches('/').split('/').collect();
        if segs.len() < 2 || !segs[1].eq_ignore_ascii_case("collections") {
            return NxmUrl::parse(url).map(NxmLink::Mod);
        }
        // <domain> / collections / <slug> / revisions / <n|latest>
        if segs.len() != 5 || !segs[3].eq_ignore_ascii_case("revisions") {
            return Err(format!("unrecognized collection link shape: {url}"));
        }
        let slug = segs[2];
        if slug.is_empty() || !slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("bad collection slug in {url}"));
        }
        // The alpha-era form put a numeric collection ID here instead of a slug.
        // Refused by name rather than mis-parsed as a slug: nothing downstream
        // has a collection-ID code path, so accepting it would fail later and
        // less clearly.
        if slug.len() < 6 && slug.chars().all(|c| c.is_ascii_digit()) {
            return Err(
                "that is an old numeric collection link; open the collection page and use its \
                 current link instead"
                    .to_string(),
            );
        }
        let revision = if segs[4].eq_ignore_ascii_case("latest") {
            None
        } else {
            Some(
                segs[4]
                    .parse::<u32>()
                    .map_err(|_| format!("bad revision in {url}"))?,
            )
        };
        Ok(NxmLink::Collection(NxmCollection {
            game: segs[0].to_ascii_lowercase(),
            slug: slug.to_string(),
            revision,
        }))
    }
}

/// The validated account (subset of `users/validate`).
#[derive(Debug, Clone)]
pub struct Account {
    pub name: String,
    pub user_id: u64,
    pub is_premium: bool,
    /// Whether the token these came from had its signature checked.
    ///
    /// `false` whenever Nexus signs with a key it does not publish, which is
    /// where access tokens stand - see `oauth::claims`. Carried so the fact is
    /// reportable rather than silent; nothing decides anything on it.
    pub verified: bool,
}

/// Whether this account may be shown adult mod metadata.
///
/// Nexus keeps the answer on the account, not in the v1 API: it is
/// `preferences { adult }` on their GraphQL v2 endpoint, scoped to the bearer
/// token (see [`oauth::adult_preference`]). Vortex, Nexus's own manager, gates on
/// that preference alone and leaves age verification to the website, so Eidos
/// does the same rather than second-guessing who has verified what.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AdultPolicy {
    /// The account has adult content switched on.
    Allowed,
    /// The account has it switched off.
    Denied,
    /// Not signed in, the preference could not be read, or the cached answer has
    /// aged out. Hides, exactly like [`AdultPolicy::Denied`], but says something
    /// different to the user: "we could not check" is not "you said no".
    #[default]
    Unknown,
}

impl AdultPolicy {
    /// The single place permission is decided. Only `Allowed` shows.
    pub fn shows_adult(self) -> bool {
        matches!(self, AdultPolicy::Allowed)
    }
}

/// Why a mod's metadata was withheld.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HiddenReason {
    /// Adult mod; the account has adult content switched off.
    AdultDenied,
    /// Adult mod; the account's preference could not be read.
    AdultUnknown,
    /// The payload carried no content rating, so it is treated as adult. Kept
    /// distinct because "we could not confirm this mod's rating" and "your
    /// account hides adult content" have different fixes - and because if the
    /// field ever moves, EVERY mod lands here, which is a signal worth reading.
    RatingUnknown,
    /// Nexus reports the mod as unavailable (hidden or deleted upstream).
    Unavailable,
}

/// The title shown in place of a withheld mod. A constant, never anything
/// derived from the payload.
pub const HIDDEN_TITLE: &str = "Adult content (hidden)";

impl HiddenReason {
    /// What to tell the user, in words that leak nothing about the mod.
    pub fn message(self) -> &'static str {
        match self {
            HiddenReason::AdultDenied => {
                "Hidden because adult content is turned off on your Nexus account. Change it at \
                 https://next.nexusmods.com/settings/content-blocking, then sign in again in Eidos."
            }
            HiddenReason::AdultUnknown => {
                "Hidden: Eidos could not confirm your Nexus content settings. Sign in again to retry."
            }
            HiddenReason::RatingUnknown => {
                "Hidden: Eidos could not confirm this mod's content rating."
            }
            HiddenReason::Unavailable => "This mod is no longer available on Nexus Mods.",
        }
    }
}

/// Proof that a mod's rating has been resolved and found showable.
///
/// The fields are private and there is no public constructor, so the only way to
/// hold one is to have called [`Nexus::mod_info`] - which is what makes it
/// impossible to reach [`Nexus::file_info`] or [`Nexus::download_link`] without
/// having passed the gate first. The compiler enforces the ordering that a
/// convention would only describe.
#[derive(Debug, Clone, Copy)]
pub struct ModGate {
    adult: bool,
    hidden: Option<HiddenReason>,
}

impl ModGate {
    /// Whether this mod's metadata may be shown.
    pub fn visible(&self) -> bool {
        self.hidden.is_none()
    }
    /// Why it may not be, if it may not.
    pub fn reason(&self) -> Option<HiddenReason> {
        self.hidden
    }
    /// Whether Nexus flags this mod as adult (independent of the account's setting).
    pub fn is_adult(&self) -> bool {
        self.adult
    }
}

/// What an MD5 lookup recovered about an archive with no sidecar.
#[derive(Debug, Clone)]
pub struct Md5Match {
    pub mod_id: u64,
    pub file_id: u64,
    /// The file's display name on Nexus ("Main file"), which is what the
    /// sidecar's `name=` key holds.
    pub file_name: String,
    /// The archive's own name as Nexus knows it, for the `fileName=` key.
    pub archive_name: String,
    pub file_version: String,
    pub remote: RemoteMod,
}

/// Remote mod metadata (subset of `games/{game}/mods/{id}`).
///
/// When [`Self::hidden`] is set, the descriptive fields have already been blanked
/// inside [`Nexus::mod_info`]: a withheld mod's name and summary never leave this
/// crate, so no display site can leak one by forgetting to check. Only `version`
/// survives, because it is what the update check compares and a version string
/// describes nothing.
#[derive(Debug, Clone)]
pub struct RemoteMod {
    pub name: String,
    pub version: String,
    pub summary: String,
    /// Who is CREDITED for the mod - free text the author wrote, often a team
    /// name, and not necessarily a Nexus account.
    pub author: String,
    /// The Nexus account that uploaded it, and the profile page Nexus gives for
    /// it. Unlike `author` this really is an account, which is why the link
    /// hangs off it.
    pub uploader: String,
    pub uploader_url: String,
    pub category_id: Option<u64>,
    pub available: bool,
    /// Nexus's own rating: `Some(true)` adult, `Some(false)` not, `None` when the
    /// payload said nothing - which is treated as adult.
    pub adult: Option<bool>,
    /// The capability token [`Nexus::file_info`] and [`Nexus::download_link`]
    /// require, and the single answer to "was this withheld, and why"
    /// ([`ModGate::visible`] / [`ModGate::reason`]).
    pub gate: ModGate,
}

impl RemoteMod {
    /// Apply the gate to a `games/{game}/mods/{id}` payload.
    ///
    /// Split out from [`Nexus::mod_info`], which is that one request followed by
    /// this one decision, so the decision can be tested against real payloads
    /// without a network - and so there is exactly one copy of it to audit.
    ///
    /// Fail closed at every step: a payload with no rating is treated as adult,
    /// and an unreadable account preference hides rather than shows. Every way
    /// this can be wrong ends with too little on screen, never too much.
    pub(crate) fn from_payload(v: &serde_json::Value, policy: AdultPolicy) -> RemoteMod {
        let adult = adult_flag(v);
        let available = v.get("available").and_then(|x| x.as_bool()).unwrap_or(true);
        let hidden = match (adult, policy, available) {
            // Unavailable outranks the rest: Nexus has taken the page down, so
            // there is nothing to show whatever the account allows.
            (_, _, false) => Some(HiddenReason::Unavailable),
            (Some(false), _, _) => None,
            (Some(true), AdultPolicy::Allowed, _) => None,
            (Some(true), AdultPolicy::Denied, _) => Some(HiddenReason::AdultDenied),
            (Some(true), AdultPolicy::Unknown, _) => Some(HiddenReason::AdultUnknown),
            (None, _, _) => Some(HiddenReason::RatingUnknown),
        };

        let redact = hidden.is_some();
        RemoteMod {
            // Blanked rather than replaced with the placeholder: a caller that
            // prints this without checking shows nothing, not a wrong name.
            name: if redact { String::new() } else { s(v, "name") },
            // Kept either way. A version string describes nothing, and comparing
            // it is the whole point of the update check - withholding it would
            // break update detection for a mod the user already has installed.
            version: s(v, "version"),
            summary: if redact {
                String::new()
            } else {
                s(v, "summary")
            },
            // Descriptive metadata from the mod page, so it goes behind the same
            // gate as the name and the summary. A withheld mod must not leak who
            // made it any more than what it is called.
            author: if redact {
                String::new()
            } else {
                s(v, "author")
            },
            uploader: if redact {
                String::new()
            } else {
                s(v, "uploaded_by")
            },
            uploader_url: if redact {
                String::new()
            } else {
                s(v, "uploaded_users_profile_url")
            },
            category_id: if redact {
                None
            } else {
                v.get("category_id").and_then(|x| x.as_u64())
            },
            available,
            adult,
            gate: ModGate {
                adult: adult.unwrap_or(true),
                hidden,
            },
        }
    }

    /// Whether this mod's metadata was withheld.
    pub fn hidden(&self) -> Option<HiddenReason> {
        self.gate.reason()
    }
    /// What to show in a list in place of the real name: the mod's name when it
    /// may be shown, the neutral placeholder when it may not.
    pub fn display_name(&self) -> &str {
        if self.gate.visible() {
            &self.name
        } else {
            HIDDEN_TITLE
        }
    }
}

/// Remote file metadata (subset of `.../files/{file_id}`).
#[derive(Debug, Clone)]
pub struct RemoteFile {
    /// Display name of the file entry.
    pub name: String,
    /// The actual archive file name (what lands on disk).
    pub file_name: String,
    pub version: String,
    pub mod_version: String,
    pub category_id: Option<u64>,
    pub description: String,
    /// Total bytes, so a download can be shown as a percentage from the first
    /// instant rather than as a byte count with no end in sight.
    pub size_in_bytes: u64,
}

/// Nexus rate-limit budget from the `X-RL-*` response headers. Fields are `None`
/// until a reply carrying them is seen, and `None` always means "go ahead": a
/// fresh client has no headers yet, and the request that would teach it the
/// budget must be allowed out or the client deadlocks before it ever starts.
#[derive(Debug, Clone, Copy, Default)]
pub struct RateLimits {
    pub hourly_remaining: Option<i64>,
    pub daily_remaining: Option<i64>,
    /// Unix seconds at which a spent hourly budget refills. COMPUTED from the
    /// UTC hour boundary, not parsed from `X-RL-Hourly-Reset`: the two reset
    /// headers are documented in different formats (`2019-02-01T12:00:00+00:00`
    /// against `2019-02-02 00:00:00 +0000`), and Nexus documents the rule itself
    /// ("the hourly quota resets each hour", "daily at 00:00 GMT"), so deriving
    /// the boundary needs no date parser and no new dependency.
    pub hourly_reset: Option<u64>,
    /// Unix seconds at which a spent daily budget refills (next 00:00 UTC).
    pub daily_reset: Option<u64>,
    /// Set by a 429 that arrived while the budget still showed requests left -
    /// i.e. the separate burst guard in front of the API, not the quota. Short
    /// back-off rather than idling until the next hour.
    pub blocked_until: Option<u64>,
}

/// The next UTC hour boundary at or after `now`.
fn next_hour_utc(now: u64) -> u64 {
    (now / 3600 + 1) * 3600
}

/// The next UTC midnight at or after `now`.
fn next_midnight_utc(now: u64) -> u64 {
    (now / 86_400 + 1) * 86_400
}

/// How long to stand down after a 429 that the quota does not explain.
const BURST_BACKOFF: u64 = 60;

/// The one phrase every rate-limit refusal carries, whether it came from a 429
/// or from the pre-flight check that stopped a request being sent at all.
///
/// It exists because the callers used to test for the condition themselves, and
/// disagreed: `check_updates` matched `"rate limited"` while the CLI matched
/// `"429"`, so a pre-flight refusal - which contains no status code - would have
/// stopped one loop and left the other hammering an exhausted account. Both now
/// route through [`is_rate_limited`], which cannot drift from the messages.
pub const RATE_LIMITED: &str = "rate limited by Nexus";

/// Whether an error string is one of ours meaning "the budget is spent".
pub fn is_rate_limited(err: &str) -> bool {
    err.contains(RATE_LIMITED)
}

/// What [`Nexus::connect`] decided to do, separated from doing it so the rule
/// can be tested without a network, a clock or a config file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CredentialChoice {
    /// A stored access token that is still fresh.
    Bearer,
    /// A stored session whose access token needs renewing first.
    Refresh,
    /// No usable session. There is no fallback: without an OAuth session there
    /// is no request Eidos is allowed to make.
    None,
}

/// Five minutes of skew, matching MO2: a token that expires mid-request is a
/// failure the user cannot act on, so treat "nearly expired" as expired.
const TOKEN_SKEW: Duration = Duration::from_secs(300);

fn choose_credential(
    creds: &eidos_instance::settings::NexusCreds,
    now: u64,
    can_refresh: bool,
) -> CredentialChoice {
    if creds.has_oauth() {
        let stale = creds.expires_at <= now.saturating_add(TOKEN_SKEW.as_secs());
        if !stale {
            return CredentialChoice::Bearer;
        }
        // Renewing needs BOTH a refresh token and a registered client_id. Without
        // the client_id there is no request we are allowed to make.
        let renewable = can_refresh
            && creds
                .refresh_token
                .as_deref()
                .is_some_and(|r| !r.is_empty());
        if renewable {
            return CredentialChoice::Refresh;
        }
    }
    CredentialChoice::None
}

/// How a request proves who it is.
///
/// One variant, on purpose. It was an enum over `{ApiKey, Bearer}` until Nexus
/// required personal API keys gone from the client entirely; the shape is kept
/// so the header logic stays in one named place rather than inlined at every
/// call site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credential {
    /// An OAuth access token, as `Authorization: Bearer <token>`.
    Bearer(String),
}

/// The Nexus v1 API client.
pub struct Nexus {
    agent: ureq::Agent,
    credential: Credential,
    limits: std::cell::Cell<RateLimits>,
    /// Whether this account may be shown adult metadata. Defaults to
    /// [`AdultPolicy::Unknown`], so a client built without stating a policy
    /// hides adult content rather than leaking it - forgetting is safe.
    adult: AdultPolicy,
    /// CDN node names the user ranked, best first. Empty means "whatever Nexus
    /// offers first", which is what every client did before this existed.
    preferred_servers: Vec<String>,
}

/// Choose a mirror from what Nexus offered, honouring a ranked preference.
///
/// Split out and pure because the interesting cases have nothing to do with
/// HTTP: a preference naming a node that is not on offer today, a node named
/// with different capitalisation than last week, and an empty preference, which
/// must behave exactly as the code did before preferences existed.
///
/// Matching is case-insensitive and by substring, because the label Nexus
/// returns for one node is not stable enough to compare whole: the same CDN has
/// come back as "Nexus CDN" and "Nexus Global CDN". A preference of "nexus"
/// should keep matching it.
/// The mirror list a collection's `download_link` endpoint answers with.
///
/// Its own function because the envelope differs from the one v1 uses for mods:
/// the mirrors sit under `download_links` rather than being the top-level array.
/// Pulled out so the shape can be tested without a network or an account.
pub(crate) fn pick_collection_mirror(
    body: &serde_json::Value,
    preferred: &[String],
) -> Result<String, String> {
    let list = body
        .get("download_links")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Nexus answered without a download link for this collection".to_string())?;
    let mirrors: Vec<(String, String)> = list
        .iter()
        .map(|m| {
            let label = ["short_name", "name"]
                .iter()
                .filter_map(|k| m.get(*k).and_then(|v| v.as_str()))
                .find(|s| !s.is_empty())
                .unwrap_or_default()
                .to_string();
            let uri = m
                .get("URI")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            (label, uri)
        })
        .filter(|(_, uri)| !uri.is_empty())
        .collect();
    pick_mirror(&mirrors, preferred)
        .ok_or_else(|| "Nexus listed no usable mirror for this collection".to_string())
}

pub(crate) fn pick_mirror(mirrors: &[(String, String)], preferred: &[String]) -> Option<String> {
    for want in preferred {
        let want = want.trim().to_ascii_lowercase();
        if want.is_empty() {
            continue;
        }
        if let Some((_, uri)) = mirrors
            .iter()
            .find(|(name, _)| name.to_ascii_lowercase().contains(&want))
        {
            return Some(uri.clone());
        }
    }
    // Nothing ranked matched: Nexus's own first choice, never nothing. A
    // preference is an ordering, not a filter - refusing to download because a
    // favourite node is busy would be a worse program than one with no
    // preference at all.
    mirrors.first().map(|(_, uri)| uri.clone())
}

/// One credentials read-modify-write at a time, process-wide.
///
/// Nexus rotates the refresh token on every renewal, so two jobs that both saw
/// an expired token (the startup account check and a click, say, now that the
/// GUI runs them on a blocking pool rather than one after another) would both
/// spend the same refresh token, and the second would fail or get the session
/// revoked. A browser sign-in that stores its new session while a renewal is
/// in flight would also be overwritten by the renewal's stale copy, putting the
/// previous account back. Everything that loads, edits and saves `nexus.ini`
/// in this process holds this turn for the whole span.
static CREDS_TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Store a freshly granted session (a browser sign-in) under the credentials
/// turn, so a renewal running at the same moment either finishes first and is
/// replaced by this, or waits and re-reads this.
pub fn store_session(tokens: &oauth::Tokens) -> io::Result<()> {
    let _turn = CREDS_TURN.lock().unwrap_or_else(|e| e.into_inner());
    let mut creds = eidos_instance::settings::load_nexus_creds();
    creds.access_token = Some(tokens.access_token.clone());
    creds.refresh_token = Some(tokens.refresh_token.clone());
    creds.expires_at = tokens.expires_at;
    eidos_instance::settings::save_nexus_creds(&creds)
}

/// What every part of Eidos says when offline mode is on.
///
/// One sentence, in one place, because it appears wherever a Nexus call would
/// have been made and the user needs to recognise it as their own setting
/// rather than a failure.
pub const OFFLINE_MESSAGE: &str =
    "Offline mode is on - Eidos is not contacting Nexus. Turn it off in Preferences.";

fn s(v: &serde_json::Value, k: &str) -> String {
    v.get(k)
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string()
}

/// Nexus's adult rating for a mod payload, or `None` when the payload says
/// nothing - which the caller must read as "assume adult", not as "safe".
///
/// `contains_adult_content` is the v1 spelling (node-nexus-api's `IModInfo`, and
/// what a captured v1 payload carries). The other two are how the newer APIs name
/// the same thing; accepting them costs a comparison and means a payload in a
/// slightly different shape still rates correctly instead of hiding every mod.
fn adult_flag(v: &serde_json::Value) -> Option<bool> {
    ["contains_adult_content", "adult_content", "adultContent"]
        .iter()
        .find_map(|k| v.get(*k).and_then(|x| x.as_bool()))
}

/// The `version` an endorsement request must carry: the mod's installed version,
/// trimmed, or `"1.0"` when it is blank (Nexus rejects an empty version, but
/// tolerates a placeholder for mods with no recorded version).
fn endorse_version(version: &str) -> &str {
    let v = version.trim();
    if v.is_empty() {
        "1.0"
    } else {
        v
    }
}

impl Nexus {
    /// A client authenticating with an OAuth access token.
    ///
    /// The caller is responsible for handing over a token that is still valid -
    /// see `oauth::Tokens::is_expired` and `oauth::refresh`. A stale token comes
    /// back as a 401 here, which reads as "signed out" rather than as an error
    /// worth retrying.
    pub fn with_bearer(access_token: &str) -> Nexus {
        Nexus::with_credential(Credential::Bearer(access_token.trim().to_string()))
    }

    /// The same client, told what the account allows. Adult metadata is withheld
    /// unless this says [`AdultPolicy::Allowed`].
    pub fn with_adult_policy(mut self, adult: AdultPolicy) -> Nexus {
        self.adult = adult;
        self
    }

    /// What this client believes the account allows.
    pub fn adult_policy(&self) -> AdultPolicy {
        self.adult
    }

    pub fn with_credential(credential: Credential) -> Nexus {
        // Read/write timeouts detect a stalled connection (which would otherwise
        // hang a task forever and leave GUI buttons greyed) without capping the
        // total duration of a legitimately long download.
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .user_agent(format!(
                "Eidos/{} (Linux {})",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::ARCH
            ))
            .timeout_connect(Some(std::time::Duration::from_secs(10)))
            .timeout_recv_body(Some(std::time::Duration::from_secs(30)))
            .timeout_send_body(Some(std::time::Duration::from_secs(30)))
            // A non-2xx reply comes back as a RESPONSE, not an error. Nexus puts
            // the rate-limit budget in headers on a rejection too - a 429 above
            // all, the one we most need to read - and ureq 2 handed us the
            // response inside Error::Status where ureq 3 does not, so asking for
            // the response directly is how the budget stays visible. (Not on
            // EVERY reply, despite what this comment used to claim: a 401 from
            // the v1 API carries no X-RL-* headers at all, which is why
            // `capture_limits` merges instead of overwriting.)
            .http_status_as_error(false)
            .build()
            .into();
        Nexus {
            agent,
            credential,
            limits: std::cell::Cell::new(RateLimits::default()),
            adult: AdultPolicy::Unknown,
            // Read from the user's settings by `connect`, not here: a client
            // built by hand for a test has no business reading a config file.
            preferred_servers: Vec::new(),
        }
    }

    /// Rank the CDN nodes this client will prefer, best first.
    pub fn with_preferred_servers(mut self, names: Vec<String>) -> Nexus {
        self.preferred_servers = names;
        self
    }

    /// Which credential this client carries. Exposed so a caller can report the
    /// state without holding the secret itself.
    pub fn credential_kind(&self) -> &'static str {
        match self.credential {
            Credential::Bearer(_) => "oauth",
        }
    }

    /// Whether a signed-in session is stored, without touching the network.
    ///
    /// Reads a file, so it is safe to call from a UI update handler - unlike
    /// [`Nexus::connect`], which may spend a round trip renewing a token and
    /// belongs in a background task.
    /// Whether offline mode is on, without building a client.
    ///
    /// The window asks this to explain itself before a user presses something
    /// that would have gone to the network, rather than after.
    pub fn is_offline() -> bool {
        eidos_instance::settings::Settings::load().offline
    }

    pub fn have_credentials() -> bool {
        eidos_instance::settings::load_nexus_creds().has_oauth()
    }

    /// A signed-in client that knows what the account allows.
    ///
    /// The adult-content preference is cached in `nexus.ini` with a TTL rather
    /// than fetched per request: it is one extra call a day, and the setting is
    /// the user's own, changed rarely and on the website. A read that fails for
    /// ANY reason leaves the policy `Unknown`, which hides - so being offline
    /// costs the user adult metadata for that session, never the reverse.
    fn signed_in(creds: &mut eidos_instance::settings::NexusCreds, token: &str) -> Nexus {
        let now = oauth::now_unix();
        let known = creds.adult_pref(now).or_else(|| {
            let fetched = oauth::adult_preference(token)?;
            creds.adult_ok = Some(fetched);
            creds.adult_checked_at = now;
            // A failed write only costs the next session another lookup.
            let _ = eidos_instance::settings::save_nexus_creds(creds);
            Some(fetched)
        });
        let policy = match known {
            Some(true) => AdultPolicy::Allowed,
            Some(false) => AdultPolicy::Denied,
            None => AdultPolicy::Unknown,
        };
        Nexus::with_bearer(token).with_adult_policy(policy)
    }

    /// The client to use right now, from whatever is stored on this machine.
    ///
    /// Uses the signed-in OAuth session, renewing the access token first when it
    /// is stale. There is no personal-API-key fallback: a session that cannot be
    /// renewed is an error saying so, because a distributed client is not allowed
    /// to carry a personal key at all.
    pub fn connect() -> Result<Nexus, String> {
        // Offline mode, checked HERE rather than at each call site. This is the
        // one door every Nexus request goes through, so a guard on it is a
        // guard on all of them - including the ones added later by somebody who
        // has never heard of the setting.
        let prefs = eidos_instance::settings::Settings::load();
        if prefs.offline {
            return Err(OFFLINE_MESSAGE.to_string());
        }
        // One renewal at a time, process-wide, and the credentials read under
        // that turn (see CREDS_TURN). Whoever waits re-reads the file the
        // first one rewrote and finds a fresh Bearer.
        let _turn = CREDS_TURN.lock().unwrap_or_else(|e| e.into_inner());
        let mut creds = eidos_instance::settings::load_nexus_creds();
        let cfg = oauth::Config::from_env();
        match choose_credential(&creds, oauth::now_unix(), cfg.is_some()) {
            CredentialChoice::Bearer => {
                let token = creds.access_token.clone().unwrap_or_default();
                Ok(Nexus::signed_in(&mut creds, &token)
                    .with_preferred_servers(prefs.preferred_servers.clone()))
            }
            CredentialChoice::Refresh => {
                let cfg = cfg.expect("choose_credential only picks Refresh when a config exists");
                let refresh = creds.refresh_token.clone().unwrap_or_default();
                match oauth::refresh(&cfg, &refresh) {
                    Ok(t) => {
                        creds.access_token = Some(t.access_token.clone());
                        creds.refresh_token = Some(t.refresh_token);
                        creds.expires_at = t.expires_at;
                        // A failed write is not fatal: the token in hand still
                        // works, the user just signs in again next session.
                        let _ = eidos_instance::settings::save_nexus_creds(&creds);
                        Ok(Nexus::signed_in(&mut creds, &t.access_token)
                            .with_preferred_servers(prefs.preferred_servers.clone()))
                    }
                    // The refresh token is spent or revoked, and there is
                    // nothing to fall back to: signing in again is the only
                    // route, which is what the message has to say.
                    Err(e) => Err(format!(
                        "Nexus sign-in expired and could not be renewed: {e}"
                    )),
                }
            }
            CredentialChoice::None => {
                Err("not connected to Nexus: sign in from Preferences".to_string())
            }
        }
    }

    /// The most recent rate-limit budget seen (MO2's `X-RL-Hourly/Daily-Remaining`).
    pub fn rate_limits(&self) -> RateLimits {
        self.limits.get()
    }

    /// Record the budget a reply carried.
    ///
    /// A field is only overwritten when its header is actually PRESENT. Not every
    /// reply carries them - a 401 from the v1 API carries none at all - and the
    /// earlier version rebuilt the whole struct from each reply, so one such
    /// answer wiped a known-exhausted budget back to "unknown" and the pre-flight
    /// check below would wave the next request straight through.
    fn capture_limits(&self, resp: &ureq::http::Response<ureq::Body>) {
        let parse = |h: &str| {
            resp.headers()
                .get(h)
                .and_then(|v| v.to_str().ok())
                .and_then(|x| x.trim().parse::<i64>().ok())
        };
        let now = oauth::now_unix();
        let mut lim = self.limits.get();
        if let Some(h) = parse("X-RL-Hourly-Remaining") {
            lim.hourly_remaining = Some(h);
            lim.hourly_reset = (h <= 0).then(|| next_hour_utc(now));
        }
        if let Some(d) = parse("X-RL-Daily-Remaining") {
            lim.daily_remaining = Some(d);
            lim.daily_reset = (d <= 0).then(|| next_midnight_utc(now));
        }
        self.limits.set(lim);
    }

    /// A 429 the quota does not explain is the burst guard sitting in front of
    /// the API (it rejects sustained bursts regardless of budget). Stand down for
    /// a minute rather than idling until the next hour, and never synthesise a
    /// zero into the counters - they are what the server told us.
    fn note_rejection(&self, code: u16) {
        if code != 429 {
            return;
        }
        let mut lim = self.limits.get();
        let spent = |v: Option<i64>| v.is_some_and(|n| n <= 0);
        if !spent(lim.hourly_remaining) && !spent(lim.daily_remaining) {
            lim.blocked_until = Some(oauth::now_unix() + BURST_BACKOFF);
            self.limits.set(lim);
        }
    }

    /// Whether a request may be sent right now, or the reason it may not.
    ///
    /// Nexus's own rule is that an account is refused only once BOTH buckets are
    /// spent, which is why MO2, node-nexus-api and Wabbajack all track the larger
    /// of the two. Their reviewer asked for the stricter reading - stop as soon as
    /// EITHER counter reaches zero - so that is what this implements, at the cost
    /// of idling while the other bucket still has room.
    ///
    /// An exhausted bucket clears itself on the clock: past the boundary the
    /// counter goes back to "unknown" and the next request re-learns the real
    /// budget from its own headers. No probe request is needed, which is why
    /// `users/validate` is not exempted from this check even though it is said
    /// not to count against the hourly quota - issuing any request while we
    /// believe the account is exhausted is the behaviour being corrected.
    fn preflight(&self, now: u64) -> Option<String> {
        let mut lim = self.limits.get();
        let mut expired = false;

        if lim.blocked_until.is_some_and(|t| now >= t) {
            lim.blocked_until = None;
            expired = true;
        }
        if lim.hourly_reset.is_some_and(|t| now >= t) {
            (lim.hourly_remaining, lim.hourly_reset) = (None, None);
            expired = true;
        }
        if lim.daily_reset.is_some_and(|t| now >= t) {
            (lim.daily_remaining, lim.daily_reset) = (None, None);
            expired = true;
        }
        if expired {
            self.limits.set(lim);
        }

        if lim.blocked_until.is_some() {
            return Some(format!(
                "{RATE_LIMITED} - too many requests too quickly; retrying shortly"
            ));
        }
        if lim.hourly_remaining.is_some_and(|n| n <= 0) {
            return Some(format!(
                "{RATE_LIMITED} - the hourly request budget is spent; it refills at the next hour (UTC)"
            ));
        }
        if lim.daily_remaining.is_some_and(|n| n <= 0) {
            return Some(format!(
                "{RATE_LIMITED} - the daily request budget is spent; it refills at 00:00 UTC"
            ));
        }
        None
    }

    /// Whether the next request would be refused by [`Nexus::preflight`]. For
    /// loops that check before building a request, so they stop visibly instead
    /// of relying on the choke point to reject each attempt in turn.
    pub fn would_block(&self) -> bool {
        self.preflight(oauth::now_unix()).is_some()
    }

    /// The MO2 status-code mapping shared by every request (401 = the session is
    /// not accepted, 429 = rate limited, else a generic message with the code).
    fn status_err(code: u16) -> String {
        match code {
            401 => "Nexus rejected the sign-in (401) - sign in again".to_string(),
            429 => format!("{RATE_LIMITED} (429) - try again later"),
            other => format!("Nexus API error (HTTP {other})"),
        }
    }

    /// Attach the identifying headers MO2 sends on every v1 call
    /// (nxmaccessmanager.cpp addAPIHeaders) plus the bearer token.
    ///
    /// `Application-Name`/`Application-Version` are not decoration: the Nexus
    /// API acceptable-use policy requires them so usage can be attributed.
    fn with_headers<B>(&self, req: ureq::RequestBuilder<B>) -> ureq::RequestBuilder<B> {
        let req = req
            .header("Protocol-Version", "1.0.0")
            .header("Application-Name", "Eidos")
            .header("Application-Version", env!("CARGO_PKG_VERSION"));
        match &self.credential {
            Credential::Bearer(token) => req.header("Authorization", format!("Bearer {token}")),
        }
    }

    fn get(&self, path: &str) -> Result<serde_json::Value, String> {
        // Before anything is sent. Every read endpoint funnels through here, so
        // this one line is what makes "stop as soon as the budget is spent" true
        // of the whole client rather than of the loops that remembered to ask.
        if let Some(stop) = self.preflight(oauth::now_unix()) {
            return Err(stop);
        }
        let url = format!("{API_BASE}/{path}");
        // Every v1 request identifies the client, as MO2 does
        // (nxmaccessmanager.cpp addAPIHeaders): Protocol-Version plus
        // Application-Name/-Version, alongside the bearer token.
        match self.with_headers(self.agent.get(&url)).call() {
            Ok(mut resp) => {
                // Read the budget FIRST: a rejection carries it too, and a 429 is
                // exactly when the caller needs to know how long to wait. Not
                // every reply has it, which is why capture_limits merges.
                self.capture_limits(&resp);
                let code = resp.status().as_u16();
                if !resp.status().is_success() {
                    self.note_rejection(code);
                    return Err(Nexus::status_err(code));
                }
                resp.body_mut().read_json().map_err(|e| e.to_string())
            }
            Err(other) => Err(other.to_string()),
        }
    }

    /// Send a request with `form` as its body, used by the endorsement endpoints
    /// (MO2's endorseMod posts `version=<installed>`) and by Track (`mod_id`).
    /// The reply body is ignored - only success/failure matters. Captures the
    /// X-RL-* budget on success and on a Status error, exactly like [`get`].
    fn send_form(
        &self,
        req: ureq::RequestBuilder<ureq::typestate::WithBody>,
        form: &[(&str, &str)],
    ) -> Result<(), String> {
        if let Some(stop) = self.preflight(oauth::now_unix()) {
            return Err(stop);
        }
        match self.with_headers(req).send_form(form.iter().copied()) {
            Ok(resp) => {
                self.capture_limits(&resp);
                if resp.status().is_success() {
                    Ok(())
                } else {
                    let code = resp.status().as_u16();
                    self.note_rejection(code);
                    Err(Nexus::status_err(code))
                }
            }
            Err(other) => Err(other.to_string()),
        }
    }

    /// Endorse a mod: `POST games/{game}/mods/{id}/endorse` with the installed
    /// `version` (MO2's endorseMod). Nexus requires the version in the body; pass
    /// the mod's installed version, falling back to `"1.0"` when it is unknown.
    pub fn endorse(&self, game: &str, mod_id: u64, version: &str) -> Result<(), String> {
        let url = format!("{API_BASE}/games/{game}/mods/{mod_id}/endorse");
        self.send_form(
            self.agent.post(&url),
            &[("version", endorse_version(version))],
        )
    }

    /// Abstain from endorsing a mod: `POST games/{game}/mods/{id}/abstain`
    /// (MO2's "Won't endorse" / un-endorse). Same `version` requirement as
    /// [`endorse`].
    pub fn abstain(&self, game: &str, mod_id: u64, version: &str) -> Result<(), String> {
        let url = format!("{API_BASE}/games/{game}/mods/{mod_id}/abstain");
        self.send_form(
            self.agent.post(&url),
            &[("version", endorse_version(version))],
        )
    }

    /// Endorse when `endorse` is true, abstain when false - the toggling action the
    /// GUI binds to its Endorse button (it reads the mod's current `endorsed()`
    /// state to pick the direction). Returns the resulting endorsed state on success.
    pub fn set_endorsed(
        &self,
        game: &str,
        mod_id: u64,
        version: &str,
        endorse: bool,
    ) -> Result<bool, String> {
        if endorse {
            self.endorse(game, mod_id, version)?;
        } else {
            self.abstain(game, mod_id, version)?;
        }
        Ok(endorse)
    }

    /// Who this client is signed in as, read from the token itself.
    ///
    /// No request. `users/validate` is what this used to call, and it is an
    /// API-key-era endpoint that answers **401 to a Bearer token** - which was
    /// fixed once, for the sign-in flow, and left in place on the path every
    /// LAUNCH takes. The result was that a perfectly good stored session was
    /// reported as rejected on every start, and the only way out that appeared
    /// to work was signing in again - which succeeded, because the sign-in read
    /// the claims and never made the call.
    ///
    /// The signature is verified against Nexus's published key, which is what
    /// makes this trustworthy for a token that has been sitting on disk since
    /// the last session rather than arriving over TLS a moment ago.
    pub fn account(&self) -> Result<Account, String> {
        let Credential::Bearer(token) = &self.credential;
        let c = oauth::claims(token)?;
        Ok(Account {
            name: c.username,
            user_id: c.user_id,
            is_premium: c.is_premium,
            verified: c.verified,
        })
    }

    /// Mod metadata: `games/{game}/mods/{id}` (the update check reads `version`).
    ///
    /// THE GATE. This is the only place a mod's rating is known, so it is the
    /// only place it can be enforced: the descriptive fields are blanked here,
    /// before the struct exists, and the [`ModGate`] minted alongside them is what
    /// every later call demands. Anything added to [`RemoteMod`] that comes from
    /// this payload must be redacted in [`redact`] too - there is no second gate
    /// downstream to catch it.
    pub fn mod_info(&self, game: &str, mod_id: u64) -> Result<RemoteMod, String> {
        let v = self.get(&format!("games/{game}/mods/{mod_id}"))?;
        Ok(RemoteMod::from_payload(&v, self.adult))
    }

    /// The game's own category list: `games/{game}`, the `categories` array.
    ///
    /// This is where a Nexus category id gets a name and a place in a tree. It is
    /// the only source for it: a download's `.meta` records the id and nothing
    /// else, so without this table a downloaded mod's category is an integer with
    /// no meaning. MO2 fetches the same payload (`NexusInterface::requestGameInfo`
    /// -> `CategoryFactory::refreshNexusCategories`).
    ///
    /// Each entry is `(category_id, name, parent_category)`, where the parent is
    /// `false` in the JSON for a top-level category - hence the `Option`.
    pub fn game_categories(&self, game: &str) -> Result<Vec<(i32, String, Option<i32>)>, String> {
        let v = self.get(&format!("games/{game}"))?;
        let cats = v
            .get("categories")
            .and_then(|c| c.as_array())
            .ok_or_else(|| format!("Nexus returned no category list for '{game}'"))?;
        let mut out = Vec::new();
        for c in cats {
            let Some(id) = c.get("category_id").and_then(serde_json::Value::as_i64) else {
                continue;
            };
            let name = c
                .get("name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .trim();
            if name.is_empty() {
                continue;
            }
            // `parent_category` is an id for a child and literal `false` for a
            // top-level one; as_i64 on `false` is None, which is what we want.
            let parent = c.get("parent_category").and_then(serde_json::Value::as_i64);
            out.push((id as i32, name.to_string(), parent.map(|p| p as i32)));
        }
        if out.is_empty() {
            return Err(format!(
                "Nexus returned an empty category list for '{game}'"
            ));
        }
        Ok(out)
    }

    /// Identify an archive Eidos did not download, by its MD5:
    /// `games/{game}/mods/md5_search/{md5}`.
    ///
    /// Every archive dropped into `downloads/` by hand - moved from another
    /// machine, fetched in a browser, recovered from a backup - arrives with no
    /// `.meta` beside it, and stays "Untracked" forever: no mod id, so no
    /// version, no update check, no Nexus page. This is the recovery path, and
    /// it is the same one MO2 offers as Query Metadata.
    ///
    /// The reply is an ARRAY: one MD5 can match several files (a mod republished
    /// under a new file id keeps the bytes). The first match is taken, as MO2
    /// does - they describe the same file, and the alternative is asking the user
    /// a question they have no way to answer.
    pub fn md5_search(&self, game: &str, md5: &str) -> Result<Md5Match, String> {
        let v = self.get(&format!("games/{game}/mods/md5_search/{md5}"))?;
        let first = v
            .as_array()
            .and_then(|a| a.first())
            .ok_or("Nexus knows no file with that checksum")?;
        let m = first.get("mod").ok_or("the reply carried no mod")?;
        let f = first
            .get("file_details")
            .ok_or("the reply carried no file")?;
        let remote = RemoteMod::from_payload(m, self.adult);
        // A withheld mod is withheld here too: the gate exists so metadata for a
        // hidden or adult-gated mod cannot arrive through a side door.
        if let Some(why) = remote.gate.reason() {
            return Err(why.message().to_string());
        }
        // `mod_id` / `file_id` are what make the row tracked at all: without
        // them there is no update check and no Nexus page, and the sidecar this
        // writes would REMOVE the Identify button that is the only way to try
        // again. A reply missing either is a failed identification, not a
        // partial one.
        let (Some(mod_id), Some(file_id)) = (
            m.get("mod_id").and_then(|x| x.as_u64()),
            f.get("file_id").and_then(|x| x.as_u64()),
        ) else {
            return Err("Nexus answered without a mod or file id".to_string());
        };
        Ok(Md5Match {
            mod_id,
            file_id,
            // `name` is the file's DISPLAY name ("Main file"); `file_name` is
            // the archive on disk. The sidecar's `name=` key is the former -
            // MO2 shows it as the download's title.
            file_name: s(f, "name"),
            archive_name: s(f, "file_name"),
            file_version: s(f, "version"),
            remote,
        })
    }

    /// File metadata: `games/{game}/mods/{id}/files/{file_id}`.
    ///
    /// Takes the [`ModGate`] minted by [`Nexus::mod_info`], so a file's name and
    /// description cannot be fetched for a mod whose metadata is withheld: the
    /// caller has to have looked the mod up first, and this refuses if that lookup
    /// closed the gate.
    pub fn file_info(
        &self,
        gate: &ModGate,
        game: &str,
        mod_id: u64,
        file_id: u64,
    ) -> Result<RemoteFile, String> {
        if let Some(why) = gate.reason() {
            return Err(why.message().to_string());
        }
        let v = self.get(&format!("games/{game}/mods/{mod_id}/files/{file_id}"))?;
        Ok(RemoteFile {
            name: s(&v, "name"),
            file_name: s(&v, "file_name"),
            version: s(&v, "version"),
            mod_version: s(&v, "mod_version"),
            category_id: v.get("category_id").and_then(|x| x.as_u64()),
            description: s(&v, "description"),
            size_in_bytes: v
                .get("size_in_bytes")
                .and_then(|x| x.as_u64())
                // Older payloads carry only the rounded kilobyte figure. It is
                // approximate, which is fine for a progress bar and wrong for
                // anything that compares sizes - so nothing else uses it.
                .or_else(|| {
                    v.get("size_in_kb")
                        .and_then(|x| x.as_u64())
                        .map(|kb| kb * 1024)
                })
                .unwrap_or(0),
        })
    }

    /// Mod ids updated in the last period (`1d`/`1w`/`1m`) - MO2 uses this to
    /// avoid querying every installed mod on an update check.
    pub fn updated_mod_ids(&self, game: &str, period: &str) -> Result<Vec<u64>, String> {
        let v = self.get(&format!("games/{game}/mods/updated?period={period}"))?;
        Ok(v.as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|m| m.get("mod_id").and_then(|x| x.as_u64()))
                    .collect()
            })
            .unwrap_or_default())
    }

    /// Every CDN mirror Nexus offers for an `nxm://` link, in the order it
    /// returned them: `(short_name, uri)`.
    ///
    /// A free account is handed exactly one, chosen by Nexus. A premium account
    /// gets the whole list, which is the only reason ordering them is a feature
    /// at all - and why nothing here fails when there is only one.
    pub fn download_mirrors(
        &self,
        gate: &ModGate,
        nxm: &NxmUrl,
    ) -> Result<Vec<(String, String)>, String> {
        if let Some(why) = gate.reason() {
            return Err(why.message().to_string());
        }
        let mut path = format!(
            "games/{}/mods/{}/files/{}/download_link",
            nxm.game, nxm.mod_id, nxm.file_id
        );
        if let (Some(key), Some(expires)) = (&nxm.key, nxm.expires) {
            path.push_str(&format!("?key={key}&expires={expires}"));
        }
        let v = self.get(&path)?;
        let mirrors: Vec<(String, String)> = v
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|m| {
                        // `short_name` is the node's own label ("Nexus CDN",
                        // "Chicago"). Falling back to `name` and then to the
                        // URI's host keeps a mirror addressable even if Nexus
                        // renames the field.
                        let label = [s(m, "short_name"), s(m, "name")]
                            .into_iter()
                            .find(|x| !x.is_empty())
                            .unwrap_or_default();
                        (label, s(m, "URI"))
                    })
                    .filter(|(_, uri)| !uri.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        if mirrors.is_empty() {
            return Err(
                "no download mirror returned (free accounts need a fresh nxm:// link \
                        from the site's Mod Manager Download button)"
                    .to_string(),
            );
        }
        Ok(mirrors)
    }

    /// Resolve the CDN download URI for an `nxm://` link: `download_link`
    /// (+`?key=..&expires=..` for non-premium, exactly like MO2).
    ///
    /// Returns the highest-ranked mirror the user's preference names, else the
    /// first one Nexus offered - which is what this did unconditionally before
    /// the preference existed.
    pub fn download_link(&self, gate: &ModGate, nxm: &NxmUrl) -> Result<String, String> {
        // Same token as `file_info`: a mod whose page Eidos may not describe is
        // one whose files Eidos does not fetch either. The link itself carries no
        // description, but resolving it is the first step of a flow that goes on
        // to print the file name and write it into a `.meta` sidecar.
        if let Some(why) = gate.reason() {
            return Err(why.message().to_string());
        }
        let mut path = format!(
            "games/{}/mods/{}/files/{}/download_link",
            nxm.game, nxm.mod_id, nxm.file_id
        );
        if let (Some(key), Some(expires)) = (&nxm.key, nxm.expires) {
            path.push_str(&format!("?key={key}&expires={expires}"));
        }
        let v = self.get(&path)?;
        let mirrors: Vec<(String, String)> = v
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|m| {
                        let label = [s(m, "short_name"), s(m, "name")]
                            .into_iter()
                            .find(|x| !x.is_empty())
                            .unwrap_or_default();
                        (label, s(m, "URI"))
                    })
                    .filter(|(_, uri)| !uri.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        pick_mirror(&mirrors, &self.preferred_servers).ok_or_else(|| {
            "no download mirror returned (free accounts need a fresh nxm:// link \
             from the site's Mod Manager Download button)"
                .to_string()
        })
    }

    /// Read a collection revision and its member list (Nexus GraphQL v2).
    ///
    /// ONE request for the whole list, which is what makes showing a collection
    /// cheap enough to be worth doing at all - the v1 route would be three calls
    /// per member.
    ///
    /// Deliberately outside `preflight`: the v2 endpoint returns no `X-RL-*`
    /// headers, so it neither spends nor reports the v1 budget, and refusing this
    /// because a v1 counter is low would block a request that costs nothing on
    /// that ledger. It still goes through the bearer token, so an expired session
    /// is reported as such rather than silently answering as a stranger.
    ///
    /// `viewAdultContent` is sent as what the ACCOUNT allows, not as `true`. Ask
    /// for adult content the account has turned off and Nexus answers with data
    /// this crate would then have to withhold - which is the same result by a
    /// worse route, and one that puts the metadata on this machine first.
    pub fn collection_revision(
        &self,
        c: &NxmCollection,
    ) -> Result<collections::CollectionRevision, String> {
        let Credential::Bearer(token) = &self.credential;
        let view_adult = self.adult == AdultPolicy::Allowed;
        let body = collections::query_body(c, view_adult);
        let v = oauth::graphql(Some(token), &body)?;
        collections::from_payload(&v, &c.slug, self.adult)
    }

    /// Search a game's published collections (Nexus GraphQL v2), one page.
    /// Outside the v1 budget, like [`Self::collection_revision`].
    pub fn search_collections(
        &self,
        domain: &str,
        query: &str,
        sort: collections::CollectionSort,
    ) -> Result<collections::CollectionSearch, String> {
        let Credential::Bearer(token) = &self.credential;
        let view_adult = self.adult == AdultPolicy::Allowed;
        let v = oauth::graphql(
            Some(token),
            &collections::search_body(domain, query, sort, view_adult),
        )?;
        collections::search_from_payload(&v, self.adult)
    }

    /// What the Nexus pages of `ids` (all on `domain`) require, 50 mods per
    /// request (Nexus GraphQL v2). Outside the v1 budget, like
    /// [`Self::collection_revision`]. The query needs no token; the session's is
    /// sent anyway, as everywhere else. Mods Nexus does not know are absent from
    /// the result.
    pub fn mod_requirements(
        &self,
        domain: &str,
        ids: &[u64],
    ) -> Result<Vec<(u64, Requirements)>, String> {
        let Credential::Bearer(token) = &self.credential;
        let mut out = Vec::new();
        for chunk in ids.chunks(50) {
            let v = oauth::graphql(Some(token), &requirements::query_body(domain, chunk))?;
            out.extend(requirements::from_payload(&v, self.adult)?);
        }
        Ok(out)
    }

    /// A mod's Nexus page as plain text: the description, then the changelog
    /// unless the page is hidden (Nexus GraphQL v2, two requests). Outside the
    /// v1 budget, like [`Self::collection_revision`].
    pub fn mod_page(&self, domain: &str, mod_id: u64) -> Result<ModPage, String> {
        let Credential::Bearer(token) = &self.credential;
        let v = oauth::graphql(Some(token), &page::description_body(domain, mod_id))?;
        let (game_id, mut out) = page::description_from_payload(&v, self.adult)?;
        if out.hidden.is_none() {
            let v = oauth::graphql(Some(token), &page::changelog_body(game_id, mod_id))?;
            out.changelog = page::changelog_from_payload(&v)?;
        }
        Ok(out)
    }

    /// Where to download a collection revision's ARCHIVE from.
    ///
    /// This is the whole feature's foundation. Everything that makes a
    /// collection more than a shopping list - the install phases, the mod
    /// rules, the answers each scripted installer was given, the patches, the
    /// LOOT rules - is inside that archive and is returned by no API call.
    ///
    /// Two steps, because that is how Nexus spells it. The revision carries a
    /// `downloadLink` that is a RELATIVE API PATH, not a URL
    /// (`/v2/collections/335/revisions/467/download_link`); fetching that path
    /// with the session yields the same `{name, short_name, URI}` mirror list
    /// every mod download uses, so the user's server preference applies here
    /// exactly as it does everywhere else.
    ///
    /// Measured on a FREE account: this answers 200. The archive is not the
    /// premium-gated part - the member mods are. So a free account can read a
    /// collection's real recipe, which is worth knowing before deciding what
    /// the feature may offer whom.
    pub fn collection_archive_url(&self, download_link: &str) -> Result<String, String> {
        if download_link.is_empty() {
            return Err(
                "this collection revision carries no download link (Nexus did not return one)"
                    .to_string(),
            );
        }
        // `downloadLink` is a string out of the GraphQL reply, so it is remote
        // data choosing the destination of a request that carries the account's
        // OAuth token. Every other authenticated call in this crate is built
        // from `API_BASE` and can only ever address Nexus; this one has to check
        // for itself before the credential goes on it.
        let url = api_url(download_link).ok_or_else(|| {
            format!(
                "this collection's download link does not point at the Nexus API ({download_link})"
            )
        })?;
        let Credential::Bearer(token) = &self.credential;
        let mut resp = self
            .agent
            .get(&url)
            .header("Authorization", format!("Bearer {token}"))
            .header("Application-Name", "Eidos")
            .header("Application-Version", env!("CARGO_PKG_VERSION"))
            .call()
            .map_err(|e| e.to_string())?;
        if !resp.status().is_success() {
            return Err(Nexus::status_err(resp.status().as_u16()));
        }
        let body: serde_json::Value = resp.body_mut().read_json().map_err(|e| e.to_string())?;
        pick_collection_mirror(&body, &self.preferred_servers)
    }

    /// Stream a (non-API) CDN URL to `dest`. Returns the total byte count.
    ///
    /// Resume only when a strong ETag ties the saved partial to the same URL.
    /// Missing, weak or changed validators restart a complete GET.
    pub fn download(&self, url: &str, dest: &Path) -> Result<u64, String> {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = unfinished_path(dest);
        let identity_path = PathBuf::from(format!("{}.identity.json", tmp.display()));
        for path in [&tmp, &identity_path] {
            if fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_file()) {
                return Err(
                    "Download partial or identity is not a regular file; left untouched".into(),
                );
            }
        }
        let have = fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
        let mut saved = fs::read_to_string(&identity_path)
            .ok()
            .and_then(|s| DownloadIdentity::read(&s))
            .filter(|v| {
                v.url == url
                    && strong_etag(&v.etag)
                    && have > 0
                    && v.total.is_none_or(|total| have < total)
            });
        let request = request_uri(url);
        let mut req = self.agent.get(request.as_str());
        if let Some(identity) = &saved {
            req = req
                .header("Range", format!("bytes={have}-"))
                .header("If-Range", &identity.etag);
        }
        let mut resp = req.call().map_err(|e| e.to_string())?;
        if saved.as_ref().is_some_and(|identity| {
            resp.status() == 416
                || resp.status() == 206
                    && resp.headers().get("ETag").and_then(|h| h.to_str().ok())
                        != Some(identity.etag.as_str())
        }) {
            // Never splice an unvalidated response onto a previous object's bytes.
            saved = None;
            resp = self
                .agent
                .get(request.as_str())
                .call()
                .map_err(|e| e.to_string())?;
        }
        if !resp.status().is_success() {
            return Err(Nexus::status_err(resp.status().as_u16()));
        }
        let range = if resp.status() == 206 {
            let parsed = resp
                .headers()
                .get("Content-Range")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("bytes "))
                .and_then(|v| v.split_once('/'))
                .and_then(|(span, total)| {
                    let (start, end) = span.split_once('-')?;
                    Some((
                        start.parse::<u64>().ok()?,
                        end.parse::<u64>().ok()?,
                        total.parse::<u64>().ok()?,
                    ))
                });
            match parsed {
                Some((start,end,total)) if saved.as_ref().is_some_and(|v|v.total.is_none_or(|n|n==total)) && start==have && end>=start && end<total => Some((end-start+1,total)),
                _=>return Err("download server returned an invalid or mismatched Content-Range; partial retained".into()),
            }
        } else if resp.status() == 200 {
            None
        } else {
            return Err(format!(
                "unexpected download status {}; partial retained",
                resp.status()
            ));
        };
        let content_length = resp
            .headers()
            .get("Content-Length")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok());
        let identity = resp
            .headers()
            .get("ETag")
            .and_then(|h| h.to_str().ok())
            .filter(|etag| strong_etag(etag))
            .map(|etag| DownloadIdentity {
                url: url.into(),
                etag: etag.into(),
                total: range.map(|(_, n)| n).or(content_length),
            });
        let mut out = if range.is_some() {
            fs::OpenOptions::new().append(true).open(&tmp)
        } else {
            fs::File::create(&tmp)
        }
        .map_err(|e| e.to_string())?;
        // Persist a restart's truncation before its new validator; otherwise a crash
        // could pair old object bytes with the new object's ETag.
        out.sync_all().map_err(|e| e.to_string())?;
        if let Some(identity) = identity {
            fs::write(
                &identity_path,
                serde_json::json!({"url":identity.url,"etag":identity.etag,"total":identity.total})
                    .to_string(),
            )
            .map_err(|e| e.to_string())?;
            fs::File::open(&identity_path)
                .and_then(|f| f.sync_all())
                .map_err(|e| e.to_string())?;
        } else if identity_path.exists() {
            fs::remove_file(&identity_path).map_err(|e| e.to_string())?;
        }
        if let Some(parent) = tmp.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::File::open(parent)
                .and_then(|f| f.sync_all())
                .map_err(|e| e.to_string())?;
        }
        let n = copy_stream(&mut resp.into_body().into_reader(), &mut out)
            .map_err(|e| e.to_string())?;
        out.flush()
            .and_then(|_| out.sync_all())
            .map_err(|e| e.to_string())?;
        if content_length.is_some_and(|expected| expected != n)
            || range.is_some_and(|(expected, total)| {
                n != expected || have.checked_add(n) != Some(total)
            })
        {
            return Err("download range or body is incomplete; partial retained for retry".into());
        }
        fs::rename(&tmp, dest).map_err(|e| e.to_string())?;
        if identity_path.exists() {
            let _ = fs::remove_file(&identity_path);
        }
        Ok(if range.is_some() { have + n } else { n })
    }
}

struct DownloadIdentity {
    url: String,
    etag: String,
    total: Option<u64>,
}
impl DownloadIdentity {
    fn read(text: &str) -> Option<Self> {
        let v: serde_json::Value = serde_json::from_str(text).ok()?;
        Some(Self {
            url: v.get("url")?.as_str()?.into(),
            etag: v.get("etag")?.as_str()?.into(),
            total: match v.get("total")? {
                serde_json::Value::Null => None,
                n => Some(n.as_u64()?),
            },
        })
    }
}

fn strong_etag(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 2
        && bytes[0] == b'"'
        && bytes[bytes.len() - 1] == b'"'
        && bytes[1..bytes.len() - 1]
            .iter()
            .all(|&b| b == 0x21 || (0x23..=0x7e).contains(&b))
}

/// One mod whose installed version is behind the latest seen on Nexus, surfaced by
/// [`check_updates`] so the GUI can list exactly what changed without re-reading
/// every `meta.ini`.
#[derive(Debug, Clone)]
pub struct ModUpdate {
    /// The mods/ folder name (the GUI maps this back to its row).
    pub name: String,
    /// The installed version recorded in `meta.ini` (may be empty).
    pub installed: String,
    /// The newest version reported by Nexus (the installed file's successor when
    /// the update chain names one, else the mod page's version).
    pub latest: String,
    /// The successor file, when the update chain named one.
    pub file_id: Option<u64>,
}

/// The outcome of an update check shared by the CLI and GUI.
#[derive(Debug, Clone, Default)]
pub struct UpdateCheckResult {
    /// Mods with a Nexus id that were considered.
    pub checked: u32,
    /// Of those, how many a remote query was actually issued for.
    pub queried: u32,
    /// Mods now behind the latest Nexus version (`updates.len()`).
    pub updates_found: u32,
    /// The mods now behind, with their versions.
    pub updates: Vec<ModUpdate>,
    /// True if the hourly budget was exhausted and the loop stopped early, leaving
    /// some mods unchecked (MO2 stops dispatching the moment the account is spent).
    pub rate_limited: bool,
    /// The Nexus hourly request budget remaining after the check, if a reply set it.
    pub hourly_remaining: Option<i64>,
    /// The Nexus daily request budget remaining after the check, if a reply set it.
    pub daily_remaining: Option<i64>,
    /// Mods whose Nexus page has been taken down. Worth surfacing on its own:
    /// an unavailable mod will never show an update, so it would otherwise pass
    /// through a check silently and only be noticed when someone went looking
    /// for its page.
    pub unavailable: Vec<String>,
    /// Per-mod request failures; these mods were not successfully checked.
    pub failures: Vec<(String, String)>,
    /// Why the account's endorsements or tracked mods were not read, when a
    /// request failed for another reason than the budget. Those flags were
    /// left as they were.
    pub account_sync_error: Option<String>,
}

/// Run the shared CLI/GUI Nexus update check across every mod in `inst`.
/// Each mod is looked up on the domain its own `gameName` names
/// ([`GameDef::nexus_domain_for`](eidos_gamedef::GameDef::nexus_domain_for)),
/// so an Enderal SE instance checks its Skyrim SE mods on `skyrimspecialedition`.
///
/// MO2's strategy: one `updated?period=1m` bulk query per domain, then an individual
/// `mod_info` only for mods in that window's intersection OR never/long-ago
/// checked (so an update published over a month ago is not missed on a fresh
/// instance). Each queried mod has `newestVersion` and `lastNexusUpdate` written
/// back to its `meta.ini`; the GUI re-reads `update_available()` afterward to
/// refresh its row markers. The loop stops on the first 429, returning what it had.
///
/// Before the loop, two account requests (`user/endorsements`,
/// `user/tracked_mods`) set every mod's Endorsed and Tracked flags to the
/// account's ([`sync_account_flags`]); a list that was not read changes nothing.
///
/// This is blocking I/O (`ureq`); the GUI runs it through `smol::unblock`,
/// exactly like the plugin-sort task, and never on iced's executor thread. The `Instance` is
/// `Clone`, so the closure can own a clone and complete harmlessly even if the
/// user switches instances mid-check.
pub fn check_updates(
    nexus: &Nexus,
    inst: &eidos_instance::Instance,
    game: &eidos_gamedef::GameDef,
) -> Result<UpdateCheckResult, String> {
    // One "updated this month" query per domain, asked the first time a mod on
    // that domain needs it, then only fetch the intersection - stays inside the
    // API rate limits (MO2's approach).
    let mut updated: std::collections::HashMap<&str, Vec<u64>> = Default::default();

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    const MONTH: u64 = 30 * 24 * 3600;

    // One file list per (domain, mod id): two folders of one mod cost one
    // request. `None` is a failed fetch, not retried in the same run.
    let mut files: std::collections::HashMap<(&'static str, u64), Option<ModFiles>> =
        Default::default();

    let mut result = UpdateCheckResult::default();
    let flags = account::read_account_flags(nexus, &mut result);
    sync_account_flags(inst, game, &flags)
        .map_err(|e| format!("Could not save Nexus endorsements and tracking: {e}"))?;
    'mods: for m in inst.modlist() {
        let meta = inst.mod_meta(&m.name);
        let Some(mod_id) = meta.mod_id() else {
            continue;
        };
        result.checked += 1;
        let game_name = meta.game_name().filter(|n| !n.is_empty());
        let Some(domain) = game.nexus_domain_for(game_name.as_deref()) else {
            let why = match game_name {
                Some(n) => format!(
                    "its gameName '{n}' names no game Eidos knows, so its Nexus page cannot be found"
                ),
                None => format!("{} has no Nexus site Eidos knows", game.name),
            };
            result.failures.push((m.name.clone(), why));
            continue;
        };

        // The `updated?period=1m` list is only trustworthy for mods checked within
        // that window. A mod never checked - or checked over a month ago - gets an
        // individual query regardless of the intersection, else an update published
        // more than a month ago is missed forever (the common first-run case).
        let stale = meta
            .last_nexus_update()
            .map(|t| now.saturating_sub(t) > MONTH)
            .unwrap_or(true);
        if !stale {
            if !updated.contains_key(domain) {
                match nexus.updated_mod_ids(domain, "1m") {
                    Ok(ids) => {
                        updated.insert(domain, ids);
                    }
                    // An exhausted budget is a state to report, not a failure: the
                    // caller shows "the budget is spent" rather than an error
                    // toast, and nothing about the mod list is wrong - it just
                    // could not be refreshed.
                    Err(e) if is_rate_limited(&e) => {
                        result.rate_limited = true;
                        break;
                    }
                    Err(e) => return Err(e),
                }
            }
            if !updated[domain].contains(&mod_id) {
                continue;
            }
        }
        // Stop before building the request, not after it is refused. The choke
        // point in `get` would reject it anyway; checking here is what makes the
        // loop visibly stop issuing requests once the budget is spent.
        if nexus.would_block() {
            result.rate_limited = true;
            break;
        }
        result.queried += 1;

        match nexus.mod_info(domain, mod_id) {
            Ok(remote) => {
                let wanted = file_ids_to_resolve(&meta, mod_id, &remote.version);
                let mut verdict = None;
                if !wanted.is_empty() && remote.available && remote.gate.visible() {
                    let key = (domain, mod_id);
                    if let std::collections::hash_map::Entry::Vacant(slot) = files.entry(key) {
                        if nexus.would_block() {
                            result.rate_limited = true;
                            break 'mods;
                        }
                        match nexus.mod_files(&remote.gate, domain, mod_id) {
                            Ok(f) => {
                                slot.insert(Some(f));
                            }
                            Err(e) if is_rate_limited(&e) => {
                                result.rate_limited = true;
                                break 'mods;
                            }
                            // The page version still answers; the next check retries.
                            Err(_) => {
                                slot.insert(None);
                            }
                        }
                    }
                    if let Some(Some(f)) = files.get(&key) {
                        verdict = Some(decide_update(&remote.version, f, &wanted));
                    }
                }
                let Some(meta) =
                    apply_mod_update(inst, &m.name, &meta, &remote, verdict.as_ref(), now)
                        .map_err(|error| {
                            format!("Could not save update metadata for '{}': {error}", m.name)
                        })?
                else {
                    continue;
                };
                if !remote.available {
                    result.unavailable.push(m.name.clone());
                }
                if meta.update_available() {
                    result.updates.push(ModUpdate {
                        name: m.name.clone(),
                        installed: meta.version().unwrap_or_default(),
                        latest: verdict
                            .as_ref()
                            .map_or(remote.version, |v| v.newest.clone()),
                        file_id: verdict.and_then(|v| v.successor),
                    });
                }
            }
            Err(e) => {
                // Stop dispatching the moment the account is exhausted. The test
                // is the shared predicate, not a bare "429": a pre-flight refusal
                // carries no status code, and a mod id or file size that happens
                // to contain "429" must not trip it.
                if is_rate_limited(&e) {
                    result.rate_limited = true;
                    break;
                }
                // Continue checking other mods, but preserve incomplete results.
                result.failures.push((m.name.clone(), e));
            }
        }
    }

    result.updates_found = result.updates.len() as u32;
    let rl = nexus.rate_limits();
    result.hourly_remaining = rl.hourly_remaining;
    result.daily_remaining = rl.daily_remaining;
    Ok(result)
}

/// Fetch the Nexus requirements of every mod in `inst` that has a Nexus id and a
/// known domain, and cache each answer in its `meta.ini`. Returns how many mods
/// were looked up. A domain's answers are written once all its requests came
/// back; a failed request or write stops the refresh, and what was written
/// before it stays. Each write takes the instance lock and fails while another
/// thread of this process holds it, so never run this beside [`check_updates`].
pub fn refresh_requirements(
    nexus: &Nexus,
    inst: &eidos_instance::Instance,
    game: &eidos_gamedef::GameDef,
) -> Result<usize, String> {
    // domain -> mod id -> (folder, metadata read before the request)
    type Folders = Vec<(String, eidos_instance::ModMeta)>;
    let mut wanted: std::collections::BTreeMap<&str, std::collections::BTreeMap<u64, Folders>> =
        Default::default();
    for m in inst.modlist() {
        let meta = inst.mod_meta(&m.name);
        let Some(mod_id) = meta.mod_id() else {
            continue;
        };
        let game_name = meta.game_name().filter(|n| !n.is_empty());
        let Some(domain) = game.nexus_domain_for(game_name.as_deref()) else {
            continue;
        };
        wanted
            .entry(domain)
            .or_default()
            .entry(mod_id)
            .or_default()
            .push((m.name.clone(), meta));
    }
    let mut written = 0;
    for (domain, by_id) in wanted {
        let ids: Vec<u64> = by_id.keys().copied().collect();
        for (id, reqs) in nexus.mod_requirements(domain, &ids)? {
            for (name, snapshot) in by_id.get(&id).into_iter().flatten() {
                apply_requirements(inst, name, snapshot, &reqs)
                    .map_err(|e| format!("Could not save requirements for '{name}': {e}"))?;
                written += 1;
            }
        }
    }
    Ok(written)
}

/// Store `reqs` in the mod's `meta.ini` under the instance lock, on a fresh
/// copy, and only if the folder still identifies the same Nexus mod. A replaced
/// folder is left alone. Ignores the user set meanwhile are untouched.
fn apply_requirements(
    inst: &eidos_instance::Instance,
    name: &str,
    snapshot: &eidos_instance::ModMeta,
    reqs: &Requirements,
) -> io::Result<()> {
    let _lock = inst.try_lock("saving Nexus requirements")?;
    let mut meta = eidos_instance::ModMeta::read_checked(&inst.meta_path(name))?;
    if meta.mod_id() != snapshot.mod_id() || meta.game_name() != snapshot.game_name() {
        return Ok(());
    }
    meta.set_nexus_requirements(&serde_json::to_string(reqs).expect("requirements serialize"));
    meta.write(&inst.meta_path(name))
}

/// The folder's Nexus file ids for `mod_id`, when its installed version differs
/// from the page's: only then is the mod's file list worth a request.
pub(crate) fn file_ids_to_resolve(
    meta: &eidos_instance::ModMeta,
    mod_id: u64,
    page_version: &str,
) -> Vec<u64> {
    if eidos_instance::same_version(&meta.version().unwrap_or_default(), page_version) {
        return Vec::new();
    }
    let ids: Vec<u64> = meta
        .installed_files()
        .into_iter()
        .filter(|&(m, f)| m == mod_id && f != 0)
        .map(|(_, f)| f)
        .collect();
    if ids.is_empty() {
        meta.file_id().into_iter().collect()
    } else {
        ids
    }
}

fn apply_mod_update(
    inst: &eidos_instance::Instance,
    name: &str,
    snapshot: &eidos_instance::ModMeta,
    remote: &RemoteMod,
    verdict: Option<&FileVerdict>,
    now: u64,
) -> io::Result<Option<eidos_instance::ModMeta>> {
    // Network requests run without the instance lock. Only apply their fields
    // to a fresh, locked copy if the folder still identifies the same mod.
    let _lock = inst.try_lock("saving Nexus update metadata")?;
    let mut meta = eidos_instance::ModMeta::read_checked(&inst.meta_path(name))?;
    if meta.mod_id() != snapshot.mod_id() || meta.game_name() != snapshot.game_name() {
        return Ok(None);
    }
    meta.set_newest_version(verdict.map_or(remote.version.as_str(), |v| v.newest.as_str()));
    if let Some(v) = verdict {
        meta.set("nexusFileStatus", &v.status.to_string());
    }
    meta.set_last_nexus_update(now);
    meta.set_nexus_available(remote.available);
    if !remote.author.is_empty() {
        meta.set_author(&remote.author);
    }
    if !remote.uploader.is_empty() {
        meta.set_uploader(&remote.uploader, &remote.uploader_url);
    }
    meta.write(&inst.meta_path(name))?;
    Ok(Some(meta))
}

/// MO2 appends `.unfinished` to the FULL archive name (`Mod-1.0.7z.unfinished`),
/// keeping the real extension so a leftover partial maps back to its target and
/// two files differing only by extension (`Foo.7z` vs `Foo.zip`) don't collide.
/// (`Path::with_extension` would instead REPLACE `.7z`, destroying it.)
/// Where a download lives while it is still running. Public because the window
/// identifies an in-flight download by this suffix - the transfer happens in
/// another process, so the file name is the only channel between them.
pub fn unfinished_path(dest: &Path) -> PathBuf {
    PathBuf::from(format!("{}.unfinished", dest.display()))
}

fn copy_stream(r: &mut dyn Read, w: &mut dyn Write) -> io::Result<u64> {
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = r.read(&mut buf)?;
        if n == 0 {
            return Ok(total);
        }
        w.write_all(&buf[..n])?;
        total += n as u64;
    }
}

/// A CDN URI in the form the HTTP client accepts. Files uploaded before Nexus
/// moved to id-based storage keep their original name in the URI, and
/// `download_link` returns that name unencoded, spaces included; `http::Uri`
/// refuses a raw space ("invalid uri character", issue #161). After the host,
/// encode only what `http::Uri` refuses: spaces and controls, non-ASCII bytes,
/// `"`, `<`, `>`, the backtick, and a `%` that starts no escape. A `#` is encoded
/// only when a query follows it, where it can only be part of a name. Anything a
/// request already accepted goes out byte for byte as before, and an encoded URI
/// comes back unchanged.
fn request_uri(uri: &str) -> String {
    let start = uri
        .find("://")
        .map(|scheme| {
            let host = scheme + 3;
            uri[host..]
                .find(['/', '?', '#'])
                .map_or(uri.len(), |end| host + end)
        })
        .unwrap_or(0);
    let bytes = uri.as_bytes();
    let mut out = String::with_capacity(uri.len());
    out.push_str(&uri[..start]);
    for (i, &b) in bytes.iter().enumerate().skip(start) {
        let escape = b == b'%'
            && bytes.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
            && bytes.get(i + 2).is_some_and(u8::is_ascii_hexdigit);
        let encode = b <= b' '
            || b >= 0x7F
            || b"\"<>`".contains(&b)
            || (b == b'%' && !escape)
            || (b == b'#' && bytes[i..].contains(&b'?'));
        if encode {
            out.push_str(&format!("%{b:02X}"));
        } else {
            out.push(b as char);
        }
    }
    out
}

/// The file name a CDN URI downloads to: the path's last segment, percent-decoded
/// and sanitized (an encoded `../` or `/` must not survive into a path join).
pub fn file_name_from_uri(uri: &str) -> Option<String> {
    let path = uri.split('?').next()?;
    let name = path.rsplit('/').next()?;
    sanitize_file_name(&percent_decode(name))
}

/// MO2's `sanitizeFileName` (uibase `filesystemutilities.cpp`): replace control
/// chars and the Windows-illegal set `\ / : * ? " < > |` with `_`, strip trailing
/// dots/spaces, and reject the empty / `.` / `..` results (caller falls back to a
/// synthetic name). Keeps an untrusted CDN/API name from escaping the downloads dir.
pub fn sanitize_file_name(name: &str) -> Option<String> {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.trim_end_matches(['.', ' ']).to_string();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        None
    } else {
        Some(cleaned)
    }
}

/// MO2's `getDownloadFileName` uniquification: if `dir/name` already exists, return
/// the first free `<i>_<name>` (i from 1), else `name` - so re-downloading a file
/// already on disk never silently clobbers it.
pub fn unique_download_name(dir: &Path, name: &str) -> String {
    // A name is taken by ANY of its three forms: the finished archive, the
    // `.unfinished` partial of a download still arriving or paused, and the
    // sidecar that names it. Checking only the archive handed the same name to a
    // second transfer, which then appended into the first one's partial.
    let taken = |n: &str| {
        let p = dir.join(n);
        p.exists() || unfinished_path(&p).exists() || meta_path_for(&p).exists()
    };
    if !taken(name) {
        return name.to_string();
    }
    (1..)
        .map(|i| format!("{i}_{name}"))
        .find(|c| !taken(c))
        .unwrap_or_else(|| name.to_string())
}

/// Flip a download's `.meta` sidecar to `installed=true` / `uninstalled=false`
/// after the archive is installed (MO2's `markInstalled`), so the Downloads view
/// and a shared MO2 downloads folder both see it installed. No-op if no sidecar.
pub fn mark_installed(archive: &Path) -> io::Result<()> {
    let meta_path = PathBuf::from(format!("{}.meta", archive.display()));
    let Ok(text) = fs::read_to_string(&meta_path) else {
        return Ok(());
    };
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let key = line.trim_start();
        if key.starts_with("installed=") {
            out.push_str("installed=true\n");
        } else if key.starts_with("uninstalled=") {
            out.push_str("uninstalled=false\n");
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    fs::write(&meta_path, out)
}

/// The `.meta` sidecar beside a download.
pub fn meta_path_for(archive: &Path) -> PathBuf {
    PathBuf::from(format!("{}.meta", archive.display()))
}

/// A whole archive in `dir` (nothing still arriving beside it) whose `.meta`
/// names this Nexus mod and file.
pub fn find_download(dir: &Path, mod_id: u64, file_id: u64) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.is_file()
                && !p
                    .extension()
                    .is_some_and(|x| x == "meta" || x == "unfinished")
                && !unfinished_path(p).exists()
                && {
                    let meta = eidos_instance::ModMeta::read(&meta_path_for(p));
                    meta.mod_id() == Some(mod_id) && meta.file_id() == Some(file_id)
                }
        })
}

/// Set (or add) one key in a download's `.meta`, leaving every other line as it
/// was. A missing sidecar is a no-op, not an error: a manually dropped archive
/// legitimately has none.
pub fn set_download_meta_key(archive: &Path, key: &str, value: &str) -> io::Result<()> {
    let meta_path = meta_path_for(archive);
    let Ok(text) = fs::read_to_string(&meta_path) else {
        return Ok(());
    };
    let mut out = String::with_capacity(text.len() + key.len() + value.len() + 2);
    let mut written = false;
    for line in text.lines() {
        if line.trim_start().starts_with(&format!("{key}=")) {
            if !written {
                out.push_str(&format!("{key}={value}\n"));
                written = true;
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    if !written {
        out.push_str(&format!("{key}={value}\n"));
    }
    fs::write(&meta_path, out)
}

/// Read one key from a download's `.meta`.
pub fn download_meta_key(archive: &Path, key: &str) -> Option<String> {
    let text = fs::read_to_string(meta_path_for(archive)).ok()?;
    for line in text.lines() {
        if let Some(v) = line.trim_start().strip_prefix(&format!("{key}=")) {
            let v = v.trim().trim_matches('"');
            return (!v.is_empty()).then(|| v.to_string());
        }
    }
    None
}

/// The pid of the `eidos nxm` process currently fetching this archive, if one is
/// recorded AND still alive AND still an `eidos` process.
///
/// The liveness check is what makes the pid usable at all. A transfer that died
/// with the machine leaves its pid behind in the sidecar, and pids are reused:
/// signalling a stale one would kill whatever inherited the number. So the
/// recorded pid is only believed when `/proc/<pid>/comm` still says `eidos`.
pub fn live_download_pid(archive: &Path) -> Option<u32> {
    let pid: u32 = download_meta_key(archive, DOWNLOAD_PID_KEY)?.parse().ok()?;
    // A zombie is not downloading anything.
    if !process_is_alive(pid) {
        return None;
    }
    let comm = fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
    // EXACTLY `eidos`, not a prefix. The downloader is always the CLI, and a
    // prefix test matches anything the user happens to be running whose name
    // starts the same way - including this crate's own test binary, which is how
    // the looseness was caught. `comm` is truncated to 15 bytes by the kernel,
    // which "eidos" is comfortably inside.
    (comm.trim() == "eidos").then_some(pid)
}

/// Stop the `eidos nxm` process fetching this archive, and wait for it to go.
///
/// Returns `true` if one was running and has now exited. The partial and the
/// sidecar are left exactly as they are: that pair IS a paused download, and the
/// next attempt resumes it with a Range request from the length on disk.
///
/// The wait is what makes this safe to build a delete on. The transfer writes
/// straight to `<archive>.unfinished` and finishes with a rename onto the real
/// name, so unlinking those files while the process still holds the descriptor
/// would let it keep writing to the orphaned inode and then RECREATE the archive
/// - a download the user deleted, back on disk seconds later.
///
/// SIGTERM, not SIGKILL: the writes are unbuffered `write_all` calls straight to
/// the file, so the length on disk is already a truthful resume point, and the
/// default action ends a process blocked in `read()` immediately.
pub fn stop_download(archive: &Path) -> bool {
    let Some(pid) = live_download_pid(archive) else {
        return false;
    };
    // SAFETY: `pid` came from /proc a moment ago and was confirmed to be an
    // `eidos` process, which is the check that makes pid reuse survivable.
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    // Bounded: normally gone within a millisecond. The cap exists so a wedged
    // process cannot freeze the window, not because waiting long would help.
    for _ in 0..100 {
        if !process_is_alive(pid) {
            let _ = set_download_meta_key(archive, DOWNLOAD_PID_KEY, "");
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    false
}

/// Whether `pid` is a process that is still RUNNING, as opposed to one that has
/// exited and is waiting to be reaped.
///
/// `/proc/<pid>` existing is not the test. A resume started by the window is a
/// direct child of it, and the window never calls `wait` - so once it exits it
/// lingers as a zombie with its `/proc` entry fully present. Waiting for that
/// entry to vanish never succeeded: `downloadPid` was never cleared, and the
/// download could not be resumed again for the life of the session.
fn process_is_alive(pid: u32) -> bool {
    let Ok(status) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    // `comm` is parenthesised and may itself contain spaces and brackets, so the
    // state character is read after the LAST ')', not by splitting on spaces.
    let Some(after) = status.rsplit_once(')') else {
        return false;
    };
    !matches!(after.1.split_whitespace().next(), Some("Z") | Some("X"))
}

/// The sidecar key holding the fetching process's pid. Not an MO2 field - MO2
/// owns its transfers in-process and has a QNetworkReply to abort. Eidos
/// downloads in a separate `eidos nxm` process launched by the browser, so the
/// window has nothing to abort unless the process says who it is.
pub const DOWNLOAD_PID_KEY: &str = "downloadPid";

fn percent_decode(sname: &str) -> String {
    // Pure byte-level decoding: slicing the &str (`&sname[i+1..i+3]`) would panic
    // when a multi-byte UTF-8 character follows a stray '%' in a CDN URI.
    fn hex(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }
    let b = sname.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(hi), Some(lo)) = (hex(b[i + 1]), hex(b[i + 2])) {
                out.push(hi * 16 + lo);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Write the MO2-format `.meta` sidecar next to a downloaded archive, with the
/// exact key set MO2's download manager writes (minus the Qt binary blobs).
/// `game_short` is MO2's gameShortName (e.g. `SkyrimSE`), not the Nexus domain.
#[allow(clippy::too_many_arguments)]
pub fn write_download_meta(
    archive: &Path,
    game_short: &str,
    nxm: &NxmUrl,
    url: &str,
    file: &RemoteFile,
    remote_mod: &RemoteMod,
) -> io::Result<PathBuf> {
    // Defence in depth, and the reason the gate had to sit upstream of this
    // function rather than at the display sites: what goes in here is written to
    // disk, and `modName` goes on to name the directory under `mods/`. A gate
    // that only guarded the screen could not un-write either. Callers refuse a
    // hidden mod long before reaching this point; if one ever does not, refuse
    // rather than persisting a description that may not be shown.
    if let Some(why) = remote_mod.hidden() {
        return Err(io::Error::other(why.message()));
    }
    let meta_path = PathBuf::from(format!("{}.meta", archive.display()));
    let mut out = String::from("[General]\n");
    out.push_str(&format!("gameName={game_short}\n"));
    out.push_str(&format!("modID={}\n", nxm.mod_id));
    out.push_str(&format!("fileID={}\n", nxm.file_id));
    out.push_str(&format!("url=\"{url}\"\n"));
    out.push_str(&format!("name={}\n", file.name));
    out.push_str(&format!(
        "description={}\n",
        file.description.replace('\n', " ")
    ));
    out.push_str(&format!("modName={}\n", remote_mod.name));
    out.push_str(&format!("version={}\n", file.version));
    out.push_str("newestVersion=\n");
    if let Some(c) = file.category_id {
        out.push_str(&format!("fileCategory={c}\n"));
    }
    if let Some(c) = remote_mod.category_id {
        out.push_str(&format!("category={c}\n"));
    }
    if file.size_in_bytes != 0 {
        out.push_str(&format!("totalSize={}\n", file.size_in_bytes));
    }
    // Who made it, in MO2's own keys. Written HERE rather than left to the
    // first update check: the install seeder copies the sidecar into the mod's
    // meta.ini, so without these lines a mod that was just downloaded and
    // installed has no "Visit X's profile" entry until the user happens to run
    // Check for updates. The gate above already refused a hidden mod, so these
    // cannot leak a withheld name.
    if !remote_mod.author.is_empty() {
        out.push_str(&format!("author=\"{}\"\n", remote_mod.author));
    }
    if !remote_mod.uploader.is_empty() {
        out.push_str(&format!("uploader=\"{}\"\n", remote_mod.uploader));
        if remote_mod.uploader_url.starts_with("http") {
            out.push_str(&format!("uploaderUrl=\"{}\"\n", remote_mod.uploader_url));
        }
    }
    out.push_str("repository=Nexus\n");
    out.push_str("installed=false\nuninstalled=false\npaused=false\nremoved=false\n");
    fs::write(&meta_path, out)?;
    Ok(meta_path)
}

/// The MD5 of a file, lowercase hex - the fingerprint Nexus indexes archives by.
///
/// Streamed in chunks rather than read whole: a mod archive is routinely
/// hundreds of megabytes and this runs on the GUI's behalf.
pub fn md5_file(path: &Path) -> io::Result<String> {
    md5_reader(fs::File::open(path)?, &mut vec![0u8; 1 << 20])
}

/// [`md5_file`] over an already open reader, with the caller's buffer. A walk
/// that hashes a whole mod tree reuses one buffer instead of zeroing a fresh
/// megabyte per file, and hashing an open descriptor lets the caller stat that
/// same descriptor before and after.
pub fn md5_reader(mut reader: impl io::Read, buf: &mut [u8]) -> io::Result<String> {
    use md5::{Digest, Md5};
    let mut hasher = Md5::new();
    loop {
        let n = reader.read(buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Write a `.meta` for an archive identified by [`Nexus::md5_search`].
///
/// The same MO2 key set [`write_download_meta`] writes, minus what only a live
/// download knows (the CDN url): what matters is that the row stops being
/// "Untracked" and gains its mod id, name and version, so update checks and the
/// Nexus page work from here on.
pub fn write_recovered_meta(
    archive: &Path,
    game_short: &str,
    found: &Md5Match,
) -> io::Result<PathBuf> {
    // Same defence as the download path: a withheld mod must not have its
    // metadata land on disk through this door either.
    if let Some(why) = found.remote.hidden() {
        return Err(io::Error::other(why.message()));
    }
    let meta_path = PathBuf::from(format!("{}.meta", archive.display()));
    let name = archive.file_name().unwrap_or_default().to_string_lossy();
    let mut out = String::from("[General]\n");
    out.push_str(&format!("gameName={game_short}\n"));
    out.push_str(&format!("modID={}\n", found.mod_id));
    out.push_str(&format!("fileID={}\n", found.file_id));
    out.push_str(&format!("name={}\n", found.file_name));
    out.push_str(&format!("modName={}\n", found.remote.name));
    out.push_str(&format!(
        "version={}\n",
        if found.file_version.is_empty() {
            &found.remote.version
        } else {
            &found.file_version
        }
    ));
    out.push_str(&format!("newestVersion={}\n", found.remote.version));
    out.push_str(&format!("fileName={name}\n"));
    if let Some(c) = found.remote.category_id {
        out.push_str(&format!("category={c}\n"));
    }
    if let Ok(md) = fs::metadata(archive) {
        out.push_str(&format!("totalSize={}\n", md.len()));
    }
    // Same three keys as the download path: an archive identified by its MD5
    // knows who made the mod, and dropping that here would leave the recovered
    // sidecar poorer than a freshly downloaded one for no reason.
    if !found.remote.author.is_empty() {
        out.push_str(&format!("author=\"{}\"\n", found.remote.author));
    }
    if !found.remote.uploader.is_empty() {
        out.push_str(&format!("uploader=\"{}\"\n", found.remote.uploader));
        if found.remote.uploader_url.starts_with("http") {
            out.push_str(&format!("uploaderUrl=\"{}\"\n", found.remote.uploader_url));
        }
    }
    out.push_str("repository=Nexus\n");
    out.push_str("installed=false\nuninstalled=false\npaused=false\nremoved=false\n");
    fs::write(&meta_path, out)?;
    Ok(meta_path)
}

#[cfg(test)]
mod tests {
    /// The envelope the collection download-link endpoint really answers with,
    /// captured from `api.nexusmods.com` rather than imagined. It differs from
    /// the v1 mod one: the mirrors sit under `download_links`, not at the top.
    #[test]
    fn a_collections_mirror_list_is_read_out_of_its_own_envelope() {
        let body: serde_json::Value = serde_json::json!({
            "download_links": [
                { "name": "Nexus Global Content Delivery Network",
                  "short_name": "Nexus CDN",
                  "URI": "https://supporter-files.nexus-cdn.com/collections/x.7z?md5=a&expires=1" }
            ]
        });
        let url = pick_collection_mirror(&body, &[]).unwrap();
        assert!(
            url.starts_with("https://supporter-files.nexus-cdn.com/"),
            "{url}"
        );
        // The server preference applies here exactly as it does for a mod.
        let two: serde_json::Value = serde_json::json!({
            "download_links": [
                { "short_name": "Nexus CDN", "URI": "https://cdn/one" },
                { "short_name": "Paris", "URI": "https://paris/two" }
            ]
        });
        assert_eq!(
            pick_collection_mirror(&two, &["paris".to_string()]).unwrap(),
            "https://paris/two"
        );
    }

    #[test]
    fn a_collection_with_no_usable_mirror_says_so_rather_than_returning_nothing() {
        for body in [
            serde_json::json!({}),
            serde_json::json!({ "download_links": [] }),
            serde_json::json!({ "download_links": [ { "short_name": "x", "URI": "" } ] }),
        ] {
            assert!(pick_collection_mirror(&body, &[]).is_err(), "{body}");
        }
    }

    #[test]
    fn a_mirror_preference_is_an_ordering_not_a_filter() {
        let mirrors = vec![
            ("Nexus CDN".to_string(), "https://cdn/a".to_string()),
            ("Chicago".to_string(), "https://chi/b".to_string()),
            ("Paris".to_string(), "https://par/c".to_string()),
        ];
        // No preference behaves exactly as the code did before preferences
        // existed: Nexus's own first choice.
        assert_eq!(pick_mirror(&mirrors, &[]).unwrap(), "https://cdn/a");
        // A ranked name wins, wherever Nexus put it.
        assert_eq!(
            pick_mirror(&mirrors, &["paris".into()]).unwrap(),
            "https://par/c"
        );
        // Ranking is in order, and a name that is not on offer today is skipped
        // rather than fatal.
        assert_eq!(
            pick_mirror(&mirrors, &["Tokyo".into(), "Chicago".into()]).unwrap(),
            "https://chi/b"
        );
        // And when NOTHING ranked is on offer, the download still happens.
        // Refusing because a favourite node is busy would be a worse program
        // than one with no preference at all.
        assert_eq!(
            pick_mirror(&mirrors, &["Tokyo".into()]).unwrap(),
            "https://cdn/a"
        );
        // Nothing offered is the only case with no answer.
        assert_eq!(pick_mirror(&[], &["Paris".into()]), None);
    }

    #[test]
    fn a_mirror_matches_by_substring_because_nexus_renames_its_nodes() {
        // The same CDN has come back as "Nexus CDN" and as "Nexus Global CDN".
        // A preference that stopped working because a label gained a word would
        // be a setting the user has to maintain.
        let a = vec![("Nexus CDN".to_string(), "https://a".to_string())];
        let b = vec![("Nexus Global CDN".to_string(), "https://b".to_string())];
        assert_eq!(pick_mirror(&a, &["nexus".into()]).unwrap(), "https://a");
        assert_eq!(pick_mirror(&b, &["nexus".into()]).unwrap(), "https://b");
        // Blank entries in the list are skipped, not matched against everything.
        assert_eq!(
            pick_mirror(&a, &["".into(), "  ".into()]).unwrap(),
            "https://a"
        );
    }

    #[test]
    fn the_author_and_uploader_are_read_and_go_behind_the_same_gate() {
        let payload = serde_json::json!({
            "name": "Unofficial Patch",
            "version": "4.3.1",
            "summary": "fixes",
            "available": true,
            "contains_adult_content": false,
            "author": "Arthmoor, Kesta",
            "uploaded_by": "Arthmoor",
            "uploaded_users_profile_url": "https://www.nexusmods.com/users/1234",
        });
        let m = RemoteMod::from_payload(&payload, AdultPolicy::Allowed);
        assert_eq!(m.author, "Arthmoor, Kesta");
        assert_eq!(m.uploader, "Arthmoor");
        assert_eq!(m.uploader_url, "https://www.nexusmods.com/users/1234");

        // Withheld metadata means withheld: who made a mod is as descriptive as
        // what it is called, and the gate exists for the descriptive fields.
        let adult = serde_json::json!({
            "name": "Something",
            "version": "1.0",
            "summary": "x",
            "available": true,
            "contains_adult_content": true,
            "author": "Someone",
            "uploaded_by": "Someone",
            "uploaded_users_profile_url": "https://www.nexusmods.com/users/9",
        });
        let g = RemoteMod::from_payload(&adult, AdultPolicy::Denied);
        assert!(!g.gate.visible());
        assert_eq!(g.author, "");
        assert_eq!(g.uploader, "");
        assert_eq!(
            g.uploader_url, "",
            "a withheld mod must not leak its uploader's profile"
        );
        // The version still comes through - the update check depends on it.
        assert_eq!(g.version, "1.0");
    }

    #[test]
    fn a_payload_with_no_author_yields_empty_rather_than_a_placeholder() {
        let payload = serde_json::json!({
            "name": "x", "version": "1", "summary": "", "available": true,
            "contains_adult_content": false,
        });
        let m = RemoteMod::from_payload(&payload, AdultPolicy::Allowed);
        assert_eq!(m.author, "");
        assert_eq!(m.uploader_url, "");
    }

    /// A throwaway downloads dir holding one archive + its sidecar.
    fn dl_fixture(body: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("eidos-dl-{}-{}", std::process::id(), body.len()));
        let _ = fs::create_dir_all(&dir);
        let archive = dir.join("Mod-1-0.7z");
        fs::write(&archive, b"partial").unwrap();
        fs::write(meta_path_for(&archive), body).unwrap();
        archive
    }

    #[test]
    fn a_sidecar_key_is_set_in_place_without_disturbing_the_rest() {
        let a = dl_fixture("[General]\ngameName=SkyrimSE\npaused=false\nmodID=7\n");
        set_download_meta_key(&a, "paused", "true").unwrap();
        let text = fs::read_to_string(meta_path_for(&a)).unwrap();
        assert!(text.contains("paused=true"));
        assert!(
            text.contains("gameName=SkyrimSE"),
            "the other keys survive: {text}"
        );
        assert!(text.contains("modID=7"));
        assert_eq!(
            text.matches("paused=").count(),
            1,
            "set, not appended a second time"
        );
        assert_eq!(download_meta_key(&a, "paused").as_deref(), Some("true"));

        // A key that was not there is added rather than dropped on the floor.
        set_download_meta_key(&a, DOWNLOAD_PID_KEY, "4242").unwrap();
        assert_eq!(
            download_meta_key(&a, DOWNLOAD_PID_KEY).as_deref(),
            Some("4242")
        );
        // And a quoted value reads back unquoted, as the url line is written.
        set_download_meta_key(&a, "url", "\"https://x/y?expires=1\"").unwrap();
        assert_eq!(
            download_meta_key(&a, "url").as_deref(),
            Some("https://x/y?expires=1")
        );
        let _ = fs::remove_dir_all(a.parent().unwrap());
    }

    #[test]
    fn a_recorded_pid_is_only_believed_while_it_is_still_an_eidos_process() {
        let a = dl_fixture("[General]\nmodID=1\n");
        assert_eq!(live_download_pid(&a), None, "no pid recorded");

        // OUR pid: alive, but this test binary is not called `eidos`, so the
        // comm check refuses it. That check is the whole point - pids are
        // reused, and signalling a stale one kills whatever inherited it.
        set_download_meta_key(&a, DOWNLOAD_PID_KEY, &std::process::id().to_string()).unwrap();
        assert_eq!(
            live_download_pid(&a),
            None,
            "a live NON-eidos pid is refused"
        );

        // A pid that cannot exist.
        set_download_meta_key(&a, DOWNLOAD_PID_KEY, "4294967294").unwrap();
        assert_eq!(live_download_pid(&a), None);
        // Junk in a hand-edited sidecar is not a panic.
        set_download_meta_key(&a, DOWNLOAD_PID_KEY, "not-a-number").unwrap();
        assert_eq!(live_download_pid(&a), None);
        let _ = fs::remove_dir_all(a.parent().unwrap());
    }

    #[test]
    fn stopping_a_download_that_is_not_running_changes_nothing() {
        let a = dl_fixture("[General]\nmodID=1\ndownloadPid=4294967294\n");
        assert!(!stop_download(&a), "nothing to stop");
        // The partial and the sidecar are untouched: that pair IS the paused
        // download, and destroying either would lose the transfer.
        assert!(a.is_file());
        assert!(meta_path_for(&a).is_file());
        let _ = fs::remove_dir_all(a.parent().unwrap());
    }

    #[test]
    fn find_download_ignores_partials_and_other_files() {
        let dir = std::env::temp_dir().join(format!("eidos-dl-find-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let meta = |file_id: u64| format!("[General]\nmodID=42\nfileID={file_id}\n");
        for (name, file_id) in [("a.7z", 103), ("b.7z", 104)] {
            fs::write(dir.join(name), b"x").unwrap();
            fs::write(meta_path_for(&dir.join(name)), meta(file_id)).unwrap();
        }
        // b.7z is still arriving; c.7z has a sidecar and no archive yet.
        fs::write(unfinished_path(&dir.join("b.7z")), b"x").unwrap();
        fs::write(meta_path_for(&dir.join("c.7z")), meta(105)).unwrap();
        assert_eq!(find_download(&dir, 42, 103), Some(dir.join("a.7z")));
        assert_eq!(find_download(&dir, 42, 104), None);
        assert_eq!(find_download(&dir, 42, 105), None);
        assert_eq!(find_download(&dir, 43, 103), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_sidecar_is_not_an_error() {
        let dir = std::env::temp_dir().join(format!("eidos-dl-none-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let a = dir.join("Manual.7z");
        fs::write(&a, b"x").unwrap();
        // A manually dropped archive has none, and every control path has to
        // survive that rather than creating one out of nowhere.
        assert!(set_download_meta_key(&a, "paused", "true").is_ok());
        assert!(!meta_path_for(&a).exists());
        assert_eq!(download_meta_key(&a, "paused"), None);
        assert_eq!(live_download_pid(&a), None);
        assert!(!stop_download(&a));
        let _ = fs::remove_dir_all(&dir);
    }
    use super::*;

    #[test]
    fn the_md5_matches_the_rfc_1321_vectors() {
        // Published known answers. If this ever fails, every lookup returns "no
        // file with that checksum" and the reason will not point here.
        let dir = std::env::temp_dir().join(format!("eidos-md5-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        for (input, want) in [
            ("", "d41d8cd98f00b204e9800998ecf8427e"),
            ("abc", "900150983cd24fb0d6963f7d28e17f72"),
            (
                "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
                "57edf4a22be3c955ac49da2e2107b67a",
            ),
        ] {
            let f = dir.join("probe.bin");
            fs::write(&f, input).unwrap();
            assert_eq!(md5_file(&f).unwrap(), want, "MD5 of {input:?}");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_withheld_mod_cannot_land_on_disk_through_the_md5_path_either() {
        // The gate exists so metadata for a hidden or adult-gated mod cannot
        // arrive through a side door. The download path asserts this; the
        // recovery path is the same door.
        let dir = std::env::temp_dir().join(format!("eidos-gate-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let archive = dir.join("x.zip");
        fs::write(&archive, b"x").unwrap();
        let hidden = gated(&mod_payload(Some(true)), AdultPolicy::Denied);
        assert!(hidden.hidden().is_some(), "the fixture really is withheld");
        let found = Md5Match {
            mod_id: 1,
            file_id: 2,
            file_name: "Main file".into(),
            archive_name: "x.zip".into(),
            file_version: "1.0".into(),
            remote: hidden,
        };
        assert!(write_recovered_meta(&archive, "SkyrimSE", &found).is_err());
        assert!(!dir.join("x.zip.meta").exists(), "nothing was written");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_recovered_meta_carries_what_makes_a_download_tracked() {
        // The point of the recovery: a row that was "Untracked" gains the mod
        // id and version that update checks and the Nexus page need.
        let dir = std::env::temp_dir().join(format!("eidos-recov-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let archive = dir.join("Cool Mod-123-1-0.zip");
        fs::write(&archive, b"payload").unwrap();
        let found = Md5Match {
            mod_id: 123,
            file_id: 456,
            file_name: "Main file".into(),
            archive_name: "Cool Mod-123-1-0.zip".into(),
            file_version: "1.0".into(),
            remote: RemoteMod {
                name: "Cool Mod".into(),
                version: "1.1".into(),
                summary: String::new(),
                author: String::new(),
                uploader: String::new(),
                uploader_url: String::new(),
                category_id: Some(7),
                available: true,
                adult: Some(false),
                gate: shown_gate(),
            },
        };
        let meta = write_recovered_meta(&archive, "SkyrimSE", &found).unwrap();
        let body = fs::read_to_string(&meta).unwrap();
        assert!(body.contains("modID=123"), "{body}");
        assert!(body.contains("fileID=456"), "{body}");
        assert!(
            body.contains("version=1.0"),
            "the FILE version, not the mod's: {body}"
        );
        assert!(
            body.contains("newestVersion=1.1"),
            "so the update check has a target: {body}"
        );
        assert!(
            body.contains("name=Main file"),
            "the display name, not the archive: {body}"
        );
        assert!(body.contains("fileName=Cool Mod-123-1-0.zip"), "{body}");
        assert!(body.contains("totalSize=7"), "{body}");
        let _ = fs::remove_dir_all(&dir);
    }

    /// A gate for a mod that may be shown, for fixtures whose subject is not the
    /// gate itself.
    fn shown_gate() -> ModGate {
        ModGate {
            adult: false,
            hidden: None,
        }
    }

    /// A mod payload as the v1 API returns it, with the adult flag under our
    /// control. `adult: None` omits the field entirely, which is the case that
    /// must be read as "assume adult".
    fn mod_payload(adult: Option<bool>) -> serde_json::Value {
        let mut v = serde_json::json!({
            "name": "Ivy the Companion",
            "version": "3.2",
            "summary": "A summary that must not leak.",
            "category_id": 42,
            "available": true,
        });
        if let Some(a) = adult {
            v["contains_adult_content"] = serde_json::Value::Bool(a);
        }
        v
    }

    /// The gate as the client applies it: the real function, on a real payload.
    fn gated(payload: &serde_json::Value, policy: AdultPolicy) -> RemoteMod {
        RemoteMod::from_payload(payload, policy)
    }

    // ---- The age gate ------------------------------------------------------

    #[test]
    fn an_adult_mod_is_redacted_when_the_account_has_not_opted_in() {
        let m = gated(&mod_payload(Some(true)), AdultPolicy::Denied);
        assert_eq!(m.hidden(), Some(HiddenReason::AdultDenied));
        assert!(m.name.is_empty() && m.summary.is_empty() && m.category_id.is_none());
        assert!(!m.gate.visible());
    }

    #[test]
    fn an_adult_mod_is_returned_in_full_when_the_account_has_opted_in() {
        let m = gated(&mod_payload(Some(true)), AdultPolicy::Allowed);
        assert_eq!(m.hidden(), None);
        assert_eq!(m.name, "Ivy the Companion");
        assert_eq!(m.category_id, Some(42));
        assert!(m.gate.visible() && m.gate.is_adult());
    }

    #[test]
    fn a_non_adult_mod_is_untouched_by_the_gate() {
        for policy in [
            AdultPolicy::Allowed,
            AdultPolicy::Denied,
            AdultPolicy::Unknown,
        ] {
            let m = gated(&mod_payload(Some(false)), policy);
            assert_eq!(m.hidden(), None, "{policy:?}");
            assert_eq!(m.name, "Ivy the Companion");
            assert!(!m.gate.is_adult());
        }
    }

    #[test]
    fn a_payload_with_no_rating_is_treated_as_adult() {
        // The field absent must not read as "safe". Its own reason, because if
        // the API ever moves the field EVERY mod lands here, and that has to be
        // distinguishable from the user's own setting.
        let m = gated(&mod_payload(None), AdultPolicy::Allowed);
        assert_eq!(m.hidden(), Some(HiddenReason::RatingUnknown));
        assert!(m.name.is_empty());
    }

    #[test]
    fn an_unknown_account_preference_hides_rather_than_shows() {
        let m = gated(&mod_payload(Some(true)), AdultPolicy::Unknown);
        assert_eq!(m.hidden(), Some(HiddenReason::AdultUnknown));
        assert!(m.name.is_empty());
    }

    #[test]
    fn a_client_built_without_a_policy_hides_adult_content() {
        // Forgetting to state a policy must fail closed, so the default is the
        // one that hides - not the one that shows.
        assert_eq!(Nexus::with_bearer("t").adult_policy(), AdultPolicy::Unknown);
        assert!(!AdultPolicy::default().shows_adult());
    }

    #[test]
    fn a_redacted_mod_keeps_its_version_so_the_update_check_still_works() {
        // The one field that survives redaction. A user with an adult mod already
        // installed must keep seeing that an update exists.
        let m = gated(&mod_payload(Some(true)), AdultPolicy::Denied);
        assert_eq!(m.version, "3.2");
    }

    #[test]
    fn the_placeholder_and_the_explanations_contain_nothing_from_the_payload() {
        let payload = mod_payload(Some(true));
        let m = gated(&payload, AdultPolicy::Denied);
        let shown = format!("{} {}", m.display_name(), m.hidden().unwrap().message());
        for leak in ["Ivy", "Companion", "summary that must not leak", "42"] {
            assert!(!shown.contains(leak), "{shown} leaked {leak}");
        }
        assert_eq!(m.display_name(), HIDDEN_TITLE);
    }

    #[test]
    fn the_denied_explanation_points_at_the_setting_that_fixes_it() {
        assert!(HiddenReason::AdultDenied
            .message()
            .contains("next.nexusmods.com/settings/content-blocking"));
    }

    #[test]
    fn an_unavailable_mod_is_withheld_whatever_the_account_allows() {
        let mut payload = mod_payload(Some(false));
        payload["available"] = serde_json::Value::Bool(false);
        let m = gated(&payload, AdultPolicy::Allowed);
        assert_eq!(m.hidden(), Some(HiddenReason::Unavailable));
        assert!(m.name.is_empty());
    }

    #[test]
    fn a_hidden_mod_yields_no_download_sidecar() {
        // The gate has to sit upstream of persistence: `modName` from this file
        // becomes a directory name under mods/, which no display-side check
        // could ever take back.
        let dir = std::env::temp_dir().join(format!("eidos-gate-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let archive = dir.join("x.7z");
        let nxm = NxmUrl {
            game: "skyrimspecialedition".into(),
            mod_id: 1,
            file_id: 2,
            key: None,
            expires: None,
            user_id: None,
        };
        let file = RemoteFile {
            name: "Main file".into(),
            file_name: "x.7z".into(),
            version: "1.0".into(),
            mod_version: "1.0".into(),
            category_id: None,
            description: String::new(),
            size_in_bytes: 1,
        };
        let hidden = gated(&mod_payload(Some(true)), AdultPolicy::Denied);
        assert!(
            write_download_meta(&archive, "SkyrimSE", &nxm, "https://x/y", &file, &hidden).is_err()
        );
        assert!(!archive.with_extension("7z.meta").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_adult_preference_is_read_from_whichever_spelling_the_payload_uses() {
        // v1 spells it contains_adult_content; the newer APIs use other names for
        // the same thing. Accepting all three means a payload in a slightly
        // different shape rates correctly instead of hiding every mod.
        for key in ["contains_adult_content", "adult_content", "adultContent"] {
            let v = serde_json::json!({ key: true });
            assert_eq!(adult_flag(&v), Some(true), "{key}");
        }
        assert_eq!(adult_flag(&serde_json::json!({ "name": "x" })), None);
    }

    // ---- The request budget ------------------------------------------------

    /// A client whose last-seen budget is whatever the test says it is.
    fn client_with(limits: RateLimits) -> Nexus {
        let n = Nexus::with_bearer("t");
        n.limits.set(limits);
        n
    }

    const NOON: u64 = 1_700_000_000; // a fixed instant; the maths is absolute

    #[test]
    fn a_spent_hourly_budget_blocks_the_next_request_before_it_is_sent() {
        let n = client_with(RateLimits {
            hourly_remaining: Some(0),
            hourly_reset: Some(next_hour_utc(NOON)),
            ..Default::default()
        });
        let stop = n.preflight(NOON).expect("must refuse");
        assert!(is_rate_limited(&stop), "{stop}");
        assert!(stop.contains("hourly"), "{stop}");
    }

    #[test]
    fn a_spent_daily_budget_blocks_the_next_request_before_it_is_sent() {
        let n = client_with(RateLimits {
            daily_remaining: Some(0),
            daily_reset: Some(next_midnight_utc(NOON)),
            ..Default::default()
        });
        let stop = n.preflight(NOON).expect("must refuse");
        assert!(is_rate_limited(&stop) && stop.contains("daily"), "{stop}");
    }

    #[test]
    fn either_counter_reaching_zero_is_enough_to_stop() {
        // Nexus's own rule refuses only once BOTH buckets are spent, which is why
        // the reference clients track the larger of the two. Their reviewer asked
        // for the stricter reading, so one empty bucket stops us even while the
        // other still has room.
        let n = client_with(RateLimits {
            hourly_remaining: Some(0),
            hourly_reset: Some(next_hour_utc(NOON)),
            daily_remaining: Some(4_000),
            ..Default::default()
        });
        assert!(n.preflight(NOON).is_some());
    }

    #[test]
    fn an_unknown_budget_never_blocks_so_a_fresh_client_can_learn_it() {
        // The deadlock this avoids: no headers seen yet, so if "unknown" blocked,
        // the very request that would teach us the budget could never go out.
        assert!(Nexus::with_bearer("t").preflight(NOON).is_none());
    }

    #[test]
    fn an_account_with_no_budget_headers_at_all_is_never_blocked() {
        // Whatever the account tier, absent headers mean "no budget stated".
        let n = client_with(RateLimits {
            hourly_remaining: None,
            daily_remaining: None,
            ..Default::default()
        });
        assert!(n.preflight(NOON).is_none());
        assert!(!n.would_block());
    }

    #[test]
    fn the_hourly_block_lifts_at_the_next_utc_hour_and_the_budget_goes_unknown() {
        let reset = next_hour_utc(NOON);
        let n = client_with(RateLimits {
            hourly_remaining: Some(0),
            hourly_reset: Some(reset),
            ..Default::default()
        });
        assert!(n.preflight(reset - 1).is_some(), "still inside the hour");
        assert!(n.preflight(reset).is_none(), "the boundary releases it");
        // And it forgets the spent count, so the next reply re-teaches the truth
        // instead of the client carrying a stale zero forever.
        assert_eq!(n.rate_limits().hourly_remaining, None);
    }

    #[test]
    fn the_daily_block_lifts_at_the_next_utc_midnight() {
        let reset = next_midnight_utc(NOON);
        let n = client_with(RateLimits {
            daily_remaining: Some(0),
            daily_reset: Some(reset),
            ..Default::default()
        });
        assert!(n.preflight(reset - 1).is_some());
        assert!(n.preflight(reset).is_none());
    }

    #[test]
    fn the_reset_boundaries_are_the_next_ones_and_roll_over_cleanly() {
        // 23:30 rolls to the next midnight, not to hour 24 of the same day - the
        // off-by-one that a `(hour + 1) % 24` formulation invites.
        let almost_midnight = next_midnight_utc(NOON) - 1_800;
        assert_eq!(next_hour_utc(almost_midnight), next_midnight_utc(NOON));
        assert_eq!(next_midnight_utc(almost_midnight), next_midnight_utc(NOON));
        // Exactly on a boundary means the NEXT one, never "now".
        let midnight = next_midnight_utc(NOON);
        assert_eq!(next_midnight_utc(midnight), midnight + 86_400);
        assert_eq!(next_hour_utc(midnight), midnight + 3_600);
    }

    #[test]
    fn a_burst_guard_429_backs_off_briefly_rather_than_for_an_hour() {
        // A 429 while the counters still show budget is the burst guard in front
        // of the API, not the quota. Standing down until the next hour for that
        // would idle the client for up to an hour over a one-second burst.
        let n = client_with(RateLimits {
            hourly_remaining: Some(90),
            ..Default::default()
        });
        n.note_rejection(429);
        let until = n
            .rate_limits()
            .blocked_until
            .expect("burst back-off recorded");
        assert!(until <= oauth::now_unix() + BURST_BACKOFF);
        assert!(n.would_block());
        // And it is a back-off, not an invented zero: the counters still say what
        // the server said.
        assert_eq!(n.rate_limits().hourly_remaining, Some(90));
    }

    #[test]
    fn a_429_that_the_spent_budget_explains_adds_no_extra_back_off() {
        let n = client_with(RateLimits {
            hourly_remaining: Some(0),
            hourly_reset: Some(next_hour_utc(NOON)),
            ..Default::default()
        });
        n.note_rejection(429);
        assert_eq!(n.rate_limits().blocked_until, None);
    }

    #[test]
    fn every_rate_limit_refusal_is_recognised_by_the_one_predicate() {
        // The bug this locks out: the library tested for "rate limited" while the
        // CLI tested for "429", so a pre-flight refusal - which carries no status
        // code - stopped one loop and left the other hammering a spent account.
        let n = client_with(RateLimits {
            hourly_remaining: Some(0),
            hourly_reset: Some(next_hour_utc(NOON)),
            ..Default::default()
        });
        assert!(is_rate_limited(&n.preflight(NOON).unwrap()));
        assert!(is_rate_limited(&Nexus::status_err(429)));
        assert!(!is_rate_limited(&Nexus::status_err(401)));
        // A mod id or byte count that happens to contain "429" is not a budget
        // refusal, which is exactly what the old substring test got wrong.
        assert!(!is_rate_limited("Nexus API error (HTTP 500) for mod 42942"));
    }

    #[test]
    fn parses_a_full_mod_manager_link() {
        // The shape the site's "Mod Manager Download" button produces.
        let u = NxmUrl::parse(
            "nxm://SkyrimSpecialEdition/mods/107676/files/697660?key=AbC-_12&expires=1776793111&user_id=86878448",
        )
        .unwrap();
        assert_eq!(u.game, "skyrimspecialedition"); // host lowercased
        assert_eq!(u.mod_id, 107676);
        assert_eq!(u.file_id, 697660);
        assert_eq!(u.key.as_deref(), Some("AbC-_12"));
        assert_eq!(u.expires, Some(1776793111));
        assert_eq!(u.user_id, Some(86878448));
    }

    #[test]
    fn unfinished_marker_appends_keeping_the_extension() {
        // MO2's marker is "<full name>.unfinished" - the .7z must survive so the
        // partial maps back, unlike Path::with_extension which would drop it.
        assert_eq!(
            unfinished_path(Path::new("/dl/Mod-1.0.7z")),
            PathBuf::from("/dl/Mod-1.0.7z.unfinished")
        );
        // Files differing only by extension get distinct temp names.
        assert_ne!(
            unfinished_path(Path::new("/dl/Foo.7z")),
            unfinished_path(Path::new("/dl/Foo.zip"))
        );
    }

    #[test]
    fn parses_a_bare_premium_link_and_rejects_junk() {
        let u = NxmUrl::parse("nxm://fallout4/mods/123/files/456").unwrap();
        assert_eq!((u.mod_id, u.file_id), (123, 456));
        assert!(u.key.is_none());

        assert!(NxmUrl::parse("https://nexusmods.com/whatever").is_err());
        assert!(NxmUrl::parse("nxm://skyrim/mods/notanumber/files/1").is_err());
        // A collection link is not a mod file, and `NxmUrl` still says so.
        let err = NxmUrl::parse("nxm://skyrim/collections/abcd/revisions/3").unwrap_err();
        assert!(err.contains("collection"), "{err}");
    }

    #[test]
    fn a_collection_link_parses_including_latest() {
        // The shape the site actually emits. `latest` dominates real links, and
        // two other third-party clients reject it - wrongly: the API expresses
        // it as `revision: null`, not as a number.
        let NxmLink::Collection(c) =
            NxmLink::parse("nxm://skyrimspecialedition/collections/qdurkx/revisions/latest")
                .unwrap()
        else {
            panic!("expected a collection")
        };
        assert_eq!(c.game, "skyrimspecialedition");
        assert_eq!(c.slug, "qdurkx");
        assert_eq!(c.revision, None);

        let NxmLink::Collection(c) =
            NxmLink::parse("nxm://stardewvalley/collections/g14kxi/revisions/2").unwrap()
        else {
            panic!("expected a collection")
        };
        assert_eq!(c.revision, Some(2));
        assert_eq!(c.game, "stardewvalley");

        // A query string is tolerated - no observed collection link carries one,
        // but another client's serialiser preserves them, so refusing would be
        // a guess about a format nobody published.
        assert!(matches!(
            NxmLink::parse("nxm://skyrim/collections/abcdef/revisions/1?key=x&expires=9"),
            Ok(NxmLink::Collection(_))
        ));
        // Case on the literals, like every other nxm parser.
        assert!(matches!(
            NxmLink::parse("nxm://Skyrim/Collections/abcdef/Revisions/latest"),
            Ok(NxmLink::Collection(_))
        ));
    }

    #[test]
    fn a_mod_link_still_routes_to_the_mod_shape() {
        let NxmLink::Mod(m) =
            NxmLink::parse("nxm://skyrimspecialedition/mods/266/files/1234?key=abc&expires=99")
                .unwrap()
        else {
            panic!("expected a mod")
        };
        assert_eq!((m.mod_id, m.file_id), (266, 1234));
        assert_eq!(m.key.as_deref(), Some("abc"));
    }

    #[test]
    fn a_legacy_numeric_collection_link_is_refused_by_name() {
        // The alpha-era form put a numeric collection ID where the slug goes.
        // Nothing downstream has a collection-ID path, so mis-parsing it as a
        // slug would fail later and less clearly.
        let err = NxmLink::parse("nxm://skyrim/collections/123/revisions/4").unwrap_err();
        assert!(err.contains("old numeric"), "{err}");
    }

    #[test]
    fn a_malformed_collection_link_is_refused_rather_than_guessed_at() {
        for bad in [
            "nxm://skyrim/collections/abcdef",
            "nxm://skyrim/collections/abcdef/revisions",
            "nxm://skyrim/collections/abcdef/revs/1",
            "nxm://skyrim/collections//revisions/1",
            "nxm://skyrim/collections/ab-cd/revisions/1",
            "nxm://skyrim/collections/abcdef/revisions/notanumber",
        ] {
            assert!(NxmLink::parse(bad).is_err(), "{bad} should not parse");
        }
    }

    #[test]
    fn meta_sidecar_matches_mo2_keys_and_roundtrips() {
        let dir = std::env::temp_dir().join(format!("eidos-nexus-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let archive = dir.join("Dynamic String Distributor-107676-1-3-1-1765658342.7z");
        let nxm = NxmUrl::parse(
            "nxm://skyrimspecialedition/mods/107676/files/697660?key=k&expires=1&user_id=2",
        )
        .unwrap();
        let file = RemoteFile {
            name: "Dynamic String Distributor".into(),
            file_name: "Dynamic String Distributor-107676-1-3-1-1765658342.7z".into(),
            version: "1.3.1.0".into(),
            mod_version: "1.3.1".into(),
            category_id: Some(1),
            description: "Please read the changelog!".into(),
            size_in_bytes: 4_194_304,
        };
        let rmod = RemoteMod {
            name: "Dynamic String Distributor (DSD)".into(),
            version: "1.3.1".into(),
            summary: "".into(),
            author: "Sanguinet".into(),
            uploader: "Sanguinet".into(),
            uploader_url: "https://www.nexusmods.com/users/1234".into(),
            category_id: Some(42),
            available: true,
            adult: Some(false),
            gate: shown_gate(),
        };
        let meta =
            write_download_meta(&archive, "SkyrimSE", &nxm, "https://cdn/x.7z", &file, &rmod)
                .unwrap();
        let text = fs::read_to_string(&meta).unwrap();
        // The exact MO2 downloadmanager key set (sans the Qt blobs).
        for needle in [
            "[General]",
            "gameName=SkyrimSE",
            "modID=107676",
            "fileID=697660",
            "url=\"https://cdn/x.7z\"",
            "name=Dynamic String Distributor",
            "modName=Dynamic String Distributor (DSD)",
            "version=1.3.1.0",
            "fileCategory=1",
            "category=42",
            "repository=Nexus",
            "installed=false",
            // Who made it, written HERE rather than left to the first update
            // check: the install seeder copies this sidecar into the mod's
            // meta.ini, so without these a mod just downloaded and installed
            // had no "Visit X's profile" entry until somebody ran one.
            "author=\"Sanguinet\"",
            "uploader=\"Sanguinet\"",
            "uploaderUrl=\"https://www.nexusmods.com/users/1234\"",
        ] {
            assert!(text.contains(needle), "missing {needle} in:\n{text}");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cdn_uri_file_name() {
        assert_eq!(
            file_name_from_uri(
                "https://cf-files.nexus-cdn.com/1704/107676/Dynamic%20String%20Distributor-107676.7z?md5=x&expires=1"
            ),
            Some("Dynamic String Distributor-107676.7z".to_string())
        );
        assert_eq!(file_name_from_uri("https://host/"), None);
    }

    #[test]
    fn sanitizes_encoded_traversal_and_illegal_chars() {
        // %2e%2e%2f decodes to ../ - the separators must be neutralized so the
        // name can never escape the downloads dir when joined onto a path.
        let n = file_name_from_uri("https://cdn/files/%2e%2e%2fevil.7z?md5=x").unwrap();
        assert!(!n.contains('/') && !n.contains('\\'), "got {n}");
        assert_ne!(n, "..");
        assert_eq!(
            sanitize_file_name("a:b*c?.7z").as_deref(),
            Some("a_b_c_.7z")
        );
        assert_eq!(sanitize_file_name(".."), None);
        assert_eq!(
            sanitize_file_name("trailing.  ").as_deref(),
            Some("trailing")
        );
        assert_eq!(sanitize_file_name("   "), None);
    }

    #[test]
    fn unique_name_avoids_clobbering_existing_downloads() {
        let dir = std::env::temp_dir().join(format!("eidos-uniq-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(unique_download_name(&dir, "Mod.7z"), "Mod.7z");
        fs::write(dir.join("Mod.7z"), b"x").unwrap();
        assert_eq!(unique_download_name(&dir, "Mod.7z"), "1_Mod.7z");
        fs::write(dir.join("1_Mod.7z"), b"x").unwrap();
        assert_eq!(unique_download_name(&dir, "Mod.7z"), "2_Mod.7z");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn endorse_version_falls_back_to_a_placeholder() {
        // Nexus requires a non-empty version in the endorsement body; a blank or
        // whitespace-only installed version becomes the placeholder "1.0".
        assert_eq!(endorse_version("1.3.1"), "1.3.1");
        assert_eq!(endorse_version("  2.0.4  "), "2.0.4"); // trimmed
        assert_eq!(endorse_version(""), "1.0");
        assert_eq!(endorse_version("   "), "1.0");
    }

    #[test]
    fn status_err_maps_the_mo2_codes() {
        assert_eq!(
            Nexus::status_err(401),
            "Nexus rejected the sign-in (401) - sign in again"
        );
        assert!(Nexus::status_err(429).contains("429"));
        assert!(Nexus::status_err(429).contains("rate limited"));
        assert_eq!(Nexus::status_err(503), "Nexus API error (HTTP 503)");
    }

    #[test]
    fn update_check_result_defaults_are_empty() {
        // A fresh result reports nothing checked and no updates - the GUI relies on
        // these zero defaults before a check runs.
        let r = UpdateCheckResult::default();
        assert_eq!((r.checked, r.queried, r.updates_found), (0, 0, 0));
        assert!(r.updates.is_empty());
        assert!(r.failures.is_empty());
        assert!(!r.rate_limited);
        assert!(r.hourly_remaining.is_none() && r.daily_remaining.is_none());
    }

    #[test]
    fn mark_installed_flips_sidecar_and_is_a_noop_without_one() {
        let dir = std::env::temp_dir().join(format!("eidos-mark-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let archive = dir.join("M.7z");
        let meta = PathBuf::from(format!("{}.meta", archive.display()));
        fs::write(
            &meta,
            "[General]\nmodID=1\ninstalled=false\nuninstalled=false\nremoved=false\n",
        )
        .unwrap();
        mark_installed(&archive).unwrap();
        let t = fs::read_to_string(&meta).unwrap();
        assert!(t.contains("installed=true"));
        assert!(t.contains("uninstalled=false"));
        assert!(t.contains("modID=1")); // other keys preserved
                                        // No sidecar = silent no-op, not an error.
        mark_installed(&dir.join("absent.7z")).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_supporter_cdn_uri_yields_no_usable_name() {
        // The real URL from Lin's first download: Nexus serves supporter files
        // from a path whose last segment is a bare UUID. It parses fine as a
        // name, which is exactly the trap - the caller must prefer the API's
        // `file_name` and only fall back to the URI when it has an extension.
        let uri = "https://supporter-files.nexus-cdn.com/66/2a/35/\
662a3503-f985-4c27-a638-c811070e103a?expires=1785275952&h=4161fdf&md5=dQlw&user_id=86878448";
        let from_uri = file_name_from_uri(uri).unwrap();
        assert_eq!(from_uri, "662a3503-f985-4c27-a638-c811070e103a");
        assert!(!from_uri.contains('.'), "no extension, so not a file name");

        // A free-user CDN link does carry the real name, and must still work.
        let free = "https://cf-files.nexus-cdn.com/1704/186346/Dynamic%20Armor%20Physics-186346-1-0-1.zip?md5=x&expires=1";
        assert_eq!(
            file_name_from_uri(free).unwrap(),
            "Dynamic Armor Physics-186346-1-0-1.zip"
        );
    }

    #[test]
    fn the_sidecar_records_the_total_so_progress_can_be_a_percentage() {
        let dir = std::env::temp_dir().join(format!("eidos-meta-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let archive = dir.join("Thing.zip");
        let nxm = NxmUrl::parse("nxm://skyrimspecialedition/mods/1/files/2").unwrap();
        let file = RemoteFile {
            name: "Thing".into(),
            file_name: "Thing.zip".into(),
            version: "1.0".into(),
            mod_version: "1.0".into(),
            category_id: None,
            description: String::new(),
            size_in_bytes: 12_345,
        };
        let m = RemoteMod {
            name: "Thing".into(),
            version: "1.0".into(),
            summary: String::new(),
            author: String::new(),
            uploader: String::new(),
            uploader_url: String::new(),
            category_id: None,
            available: true,
            adult: Some(false),
            gate: shown_gate(),
        };
        let path =
            write_download_meta(&archive, "SkyrimSE", &nxm, "https://x/y", &file, &m).unwrap();
        let body = fs::read_to_string(&path).unwrap();
        assert!(body.contains("totalSize=12345"), "{body}");

        // A size we do not know must be ABSENT, not written as zero: the reader
        // treats 0 as "unknown" either way, but a zero on disk looks like a fact.
        let file0 = RemoteFile {
            size_in_bytes: 0,
            ..file
        };
        let p0 =
            write_download_meta(&archive, "SkyrimSE", &nxm, "https://x/y", &file0, &m).unwrap();
        assert!(!fs::read_to_string(&p0).unwrap().contains("totalSize"));
        let _ = fs::remove_dir_all(&dir);
    }

    // ---- which credential a session actually uses -------------------------
    //
    // `Nexus::connect` reads the disk, the clock and the environment; the RULE
    // it applies does not, so it is tested here directly. Since personal API keys
    // were removed at Nexus's request, these cases are about one question: when
    // there is no usable session, does the client say so rather than reach for
    // something it is not allowed to use.

    use eidos_instance::settings::NexusCreds;

    fn signed_in(expires_at: u64) -> NexusCreds {
        NexusCreds {
            access_token: Some("at".into()),
            refresh_token: Some("rt".into()),
            expires_at,
            adult_ok: None,
            adult_checked_at: 0,
        }
    }

    #[test]
    fn a_fresh_session_is_used_as_is() {
        assert_eq!(
            choose_credential(&signed_in(10_000), 1_000, true),
            CredentialChoice::Bearer
        );
    }

    #[test]
    fn a_session_expiring_within_the_skew_is_renewed_early() {
        // Expires in 60s, inside the 300s skew: renew now rather than fail
        // halfway through a download the user cannot retry cleanly.
        assert_eq!(
            choose_credential(&signed_in(1_060), 1_000, true),
            CredentialChoice::Refresh
        );
        // Comfortably outside it, so leave it alone.
        assert_eq!(
            choose_credential(&signed_in(1_400), 1_000, true),
            CredentialChoice::Bearer
        );
    }

    #[test]
    fn a_lapsed_session_that_cannot_be_renewed_is_reported_not_worked_around() {
        // No client_id registered, so no refresh is possible. There is nothing
        // else to try: this used to fall back to a personal API key, which is
        // exactly what Nexus requires a distributed client not to do.
        assert_eq!(
            choose_credential(&signed_in(500), 1_000, false),
            CredentialChoice::None
        );

        // Same when the refresh token itself is gone.
        let mut c = signed_in(500);
        c.refresh_token = None;
        assert_eq!(choose_credential(&c, 1_000, true), CredentialChoice::None);
    }

    #[test]
    fn nothing_stored_is_reported_not_guessed() {
        assert_eq!(
            choose_credential(&NexusCreds::default(), 1_000, true),
            CredentialChoice::None
        );
    }

    #[test]
    fn the_only_credential_is_a_bearer_token() {
        // There is one way to authenticate and one header it rides in. If a
        // second variant ever reappears here, it has to be a deliberate decision
        // rather than a fallback that crept back in.
        assert_eq!(Nexus::with_bearer("t").credential_kind(), "oauth");
        assert_eq!(
            Nexus::with_credential(Credential::Bearer("t".into())).credential_kind(),
            "oauth"
        );
    }
    #[test]
    fn a_download_link_out_of_a_payload_cannot_redirect_the_account_token() {
        // The one authenticated request in this crate whose URL comes from a
        // server payload rather than from API_BASE.
        for good in [
            "/v1/collections/download/12",
            "v1/collections/download/12",
            "https://api.nexusmods.com/v1/collections/download/12",
            "https://API.NexusMods.com/v1/collections/download/12",
        ] {
            assert!(api_url(good).is_some(), "{good}");
        }
        for bad in [
            "",
            "  ",
            "http://api.nexusmods.com/v1/x",
            "https://evil.example/v1/x",
            "https://api.nexusmods.com.evil.example/v1/x",
            "https://api.nexusmods.com@evil.example/v1/x",
            "ftp://api.nexusmods.com/v1/x",
            "//evil.example/v1/x",
        ] {
            assert!(api_url(bad).is_none(), "{bad}");
        }
    }
}

#[cfg(test)]
mod download_integrity_tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);

    fn serve(response: &str) -> (String, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/archive", listener.local_addr().unwrap());
        let response = response.to_owned();
        let thread = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut byte = [0];
            while !request.ends_with(b"\r\n\r\n") {
                if stream.read(&mut byte).unwrap() == 0 {
                    break;
                }
                request.push(byte[0]);
            }
            stream.write_all(response.as_bytes()).unwrap();
        });
        (url, thread)
    }

    #[test]
    fn cdn_uris_with_raw_names_become_valid_request_uris() {
        // Issue #161: an old upload's link carries its name with spaces.
        let raw = "https://cf-files.nexusmods.com/cdn/130/12345/Some Mod - Patch-12345-1-1600000000.7z?md5=Ab-1_x&expires=1700000000&user_id=1000";
        assert!(ureq::http::Uri::try_from(raw).is_err());
        let fixed = request_uri(raw);
        assert_eq!(
            fixed,
            "https://cf-files.nexusmods.com/cdn/130/12345/Some%20Mod%20-%20Patch-12345-1-1600000000.7z?md5=Ab-1_x&expires=1700000000&user_id=1000"
        );
        assert!(ureq::http::Uri::try_from(fixed.as_str()).is_ok());
        // Already encoded: unchanged, so nothing is encoded twice.
        assert_eq!(request_uri(&fixed), fixed);
        for (raw, want) in [
            ("https://h/a%20b c", "https://h/a%20b%20c"),
            ("https://h/100% done.7z", "https://h/100%25%20done.7z"),
            ("https://h/é.7z", "https://h/%C3%A9.7z"),
            ("https://h/\"<a>`.7z", "https://h/%22%3Ca%3E%60.7z"),
            ("https://h/[v2] #1.7z?k=1", "https://h/[v2]%20%231.7z?k=1"),
            ("https://h/x.7z?a=1&b=c d", "https://h/x.7z?a=1&b=c%20d"),
            ("https://h", "https://h"),
            ("https://h:8080?k=v w", "https://h:8080?k=v%20w"),
        ] {
            assert_eq!(request_uri(raw), want, "{raw}");
            assert!(ureq::http::Uri::try_from(want).is_ok(), "{want}");
        }
        // What a request already accepted goes out exactly as before: brackets
        // and the like in old names, and a fragment that no query follows.
        for kept in [
            "https://h/[SSE]{x}|y^z\\w.7z?md5=a",
            "https://h/file.7z#part",
            "https://h#x",
        ] {
            assert_eq!(request_uri(kept), kept);
            assert!(ureq::http::Uri::try_from(kept).is_ok(), "{kept}");
        }
        // No query after it: the `#` starts a fragment, as it always did.
        assert_eq!(
            request_uri("https://h/[v2] #1.7z"),
            "https://h/[v2]%20#1.7z"
        );
    }

    #[test]
    fn a_link_with_spaces_downloads_under_its_encoded_path() {
        let root = std::env::temp_dir().join(format!(
            "eidos-spaced-uri-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let dest = root.join("WAP 44 Revolver.7z");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!(
            "http://{}/cdn/130/78140/WAP 44 Revolver.7z?md5=x&expires=1",
            listener.local_addr().unwrap()
        );
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req = Vec::new();
            let mut b = [0];
            while !req.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut b).unwrap();
                req.push(b[0]);
            }
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\nWAP")
                .unwrap();
            String::from_utf8(req).unwrap()
        });
        Nexus::with_bearer("synthetic")
            .download(&url, &dest)
            .unwrap();
        let request = server.join().unwrap();
        assert!(
            request.starts_with("GET /cdn/130/78140/WAP%2044%20Revolver.7z?md5=x&expires=1 "),
            "{request}"
        );
        assert_eq!(fs::read(&dest).unwrap(), b"WAP");
        // The name still comes from the link as Nexus gave it.
        assert_eq!(
            file_name_from_uri(&url).as_deref(),
            Some("WAP 44 Revolver.7z")
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_resumed_link_with_spaces_stays_encoded_through_the_restart() {
        let root = std::env::temp_dir().join(format!(
            "eidos-spaced-resume-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let dest = root.join("Some Mod.7z");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!(
            "http://{}/cdn/Some Mod.7z?md5=x",
            listener.local_addr().unwrap()
        );
        // A partial from an earlier attempt, keyed on the link as Nexus gave it.
        fs::write(unfinished_path(&dest), b"OLD").unwrap();
        fs::write(
            format!("{}.identity.json", unfinished_path(&dest).display()),
            serde_json::json!({"url": url, "etag": "\"old\"", "total": 6}).to_string(),
        )
        .unwrap();
        let server = std::thread::spawn(move || {
            let mut requests = Vec::new();
            for reply in [
                // The object changed: the resume must be thrown away...
                "HTTP/1.1 206 Partial Content\r\nETag: \"new\"\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\nConnection: close\r\n\r\nNEW",
                // ...and the second, complete GET is the one being tested.
                "HTTP/1.1 200 OK\r\nContent-Length: 6\r\nETag: \"new\"\r\nConnection: close\r\n\r\nNEWNEW",
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut req = Vec::new();
                let mut b = [0];
                while !req.ends_with(b"\r\n\r\n") {
                    stream.read_exact(&mut b).unwrap();
                    req.push(b[0]);
                }
                stream.write_all(reply.as_bytes()).unwrap();
                requests.push(String::from_utf8(req).unwrap());
            }
            requests
        });
        Nexus::with_bearer("synthetic")
            .download(&url, &dest)
            .unwrap();
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 2);
        for request in &requests {
            assert!(
                request.starts_with("GET /cdn/Some%20Mod.7z?md5=x "),
                "{request}"
            );
        }
        assert!(requests[0].to_ascii_lowercase().contains("range: bytes=3-"));
        assert!(!requests[1].to_ascii_lowercase().contains("range:"));
        assert_eq!(fs::read(&dest).unwrap(), b"NEWNEW");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn missing_weak_or_foreign_validators_restart_without_a_range() {
        for validator in [None, Some("W/\"old\""), Some("invalid"), Some("\"old\"")] {
            let root = std::env::temp_dir().join(format!(
                "eidos-validator-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            let dest = root.join("member.zip");
            fs::write(unfinished_path(&dest), b"OLD").unwrap();
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/member", listener.local_addr().unwrap());
            if let Some(etag) = validator {
                let saved_url = if etag == "\"old\"" {
                    "http://different-object/"
                } else {
                    &url
                };
                fs::write(
                    format!("{}.identity.json", unfinished_path(&dest).display()),
                    serde_json::json!({"url":saved_url, "etag":etag,"total":6}).to_string(),
                )
                .unwrap();
            }
            let server = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                let mut req = Vec::new();
                let mut b = [0];
                while !req.ends_with(b"\r\n\r\n") {
                    stream.read_exact(&mut b).unwrap();
                    req.push(b[0]);
                }
                stream
                    .write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\nNEW",
                    )
                    .unwrap();
                String::from_utf8(req).unwrap()
            });
            Nexus::with_bearer("synthetic")
                .download(&url, &dest)
                .unwrap();
            assert!(
                !server
                    .join()
                    .unwrap()
                    .to_ascii_lowercase()
                    .contains("range:"),
                "unverified partial must restart"
            );
            assert_eq!(fs::read(&dest).unwrap(), b"NEW");
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn interrupted_downloads_resume_with_if_range_or_restart_changed_objects() {
        for (status, etag) in [
            ("206 Partial Content", "ETag: \"stable\"\r\n"),
            ("206 Partial Content", ""),
            ("206 Partial Content", "ETag: W/\"stable\"\r\n"),
            ("206 Partial Content", "ETag: \"changed\"\r\n"),
            ("416 Range Not Satisfiable", ""),
            ("200 OK", "ETag: \"changed\"\r\n"),
        ] {
            let root = std::env::temp_dir().join(format!(
                "eidos-resume-object-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            let dest = root.join("archive");
            fs::write(&dest, b"personal complete").unwrap();
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            listener.set_nonblocking(true).unwrap();
            let url = format!("http://{}/archive", listener.local_addr().unwrap());
            let stable = status.starts_with("206") && etag == "ETag: \"stable\"\r\n";
            let restarts = !stable && status != "200 OK";
            let mut replies=vec!["HTTP/1.1 200 OK\r\nContent-Length: 6\r\nETag: \"stable\"\r\nConnection: close\r\n\r\nABC".to_string(),format!("HTTP/1.1 {status}\r\n{etag}Content-Range: bytes 3-5/6\r\nContent-Length: 3\r\nConnection: close\r\n\r\nNEW")];
            if restarts {
                replies.push("HTTP/1.1 200 OK\r\nContent-Length: 3\r\nETag: \"new\"\r\nConnection: close\r\n\r\nNEW".into());
            }
            let server = std::thread::spawn(move || {
                let mut requests = Vec::new();
                for reply in replies {
                    let started = std::time::Instant::now();
                    let mut stream = loop {
                        match listener.accept() {
                            Ok((s, _)) => break s,
                            Err(e)
                                if e.kind() == std::io::ErrorKind::WouldBlock
                                    && started.elapsed() < std::time::Duration::from_secs(3) =>
                            {
                                std::thread::sleep(std::time::Duration::from_millis(2))
                            }
                            Err(_) => return requests,
                        }
                    };
                    stream
                        .set_read_timeout(Some(std::time::Duration::from_secs(3)))
                        .unwrap();
                    let mut req = Vec::new();
                    let mut b = [0];
                    while !req.ends_with(b"\r\n\r\n") {
                        stream.read_exact(&mut b).unwrap();
                        req.push(b[0]);
                    }
                    requests.push(String::from_utf8(req).unwrap());
                    stream.write_all(reply.as_bytes()).unwrap();
                }
                requests
            });
            let nexus = Nexus::with_bearer("synthetic");
            assert!(nexus.download(&url, &dest).is_err());
            assert_eq!(fs::read(&dest).unwrap(), b"personal complete");
            assert_eq!(fs::read(unfinished_path(&dest)).unwrap(), b"ABC");
            let result = nexus.download(&url, &dest);
            let requests = server.join().unwrap();
            assert!(result.is_ok(), "{status} {etag}: {result:?}");
            assert_eq!(
                fs::read(&dest).unwrap(),
                if stable {
                    b"ABCNEW".as_slice()
                } else {
                    b"NEW".as_slice()
                }
            );
            assert!(!requests[0].to_ascii_lowercase().contains("range:"));
            assert!(requests[1].to_ascii_lowercase().contains("range: bytes=3-"));
            assert!(requests[1]
                .to_ascii_lowercase()
                .contains("if-range: \"stable\""));
            if restarts {
                assert!(!requests[2].to_ascii_lowercase().contains("range:"));
            }
            assert!(!PathBuf::from(format!(
                "{}.identity.json",
                unfinished_path(&dest).display()
            ))
            .exists());
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn only_a_complete_matching_range_is_published() {
        let cases = [
            (
                "206 Partial Content",
                "Content-Range: bytes 0-2/6\r\n",
                false,
            ),
            ("206 Partial Content", "", false),
            (
                "206 Partial Content",
                "Content-Range: bytes 3-5/7\r\n",
                false,
            ),
            (
                "206 Partial Content",
                "Content-Range: bytes 3-8/9\r\n",
                false,
            ),
            ("204 No Content", "", false),
            (
                "206 Partial Content",
                "Content-Range: bytes 3-5/6\r\n",
                true,
            ),
            ("200 OK", "", true),
        ];
        for (status, range, succeeds) in cases {
            let root = std::env::temp_dir().join(format!(
                "eidos-range-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&root).unwrap();
            let dest = root.join("archive.zip");
            fs::write(&dest, b"previous complete download").unwrap();
            fs::write(unfinished_path(&dest), b"ABC").unwrap();
            let (url, server) = serve(&format!(
                "HTTP/1.1 {status}\r\n{range}ETag: \"stable\"\r\nContent-Length: 3\r\nConnection: close\r\n\r\nXYZ"
            ));
            fs::write(
                format!("{}.identity.json", unfinished_path(&dest).display()),
                serde_json::json!({"url":url,"etag":"\"stable\"","total":6}).to_string(),
            )
            .unwrap();
            let result = Nexus::with_bearer("synthetic-unused").download(&url, &dest);
            server.join().unwrap();
            assert_eq!(result.is_ok(), succeeds, "{status} {range}: {result:?}");
            if succeeds {
                assert_eq!(
                    fs::read(&dest).unwrap(),
                    if status.starts_with("200") {
                        b"XYZ".as_slice()
                    } else {
                        b"ABCXYZ".as_slice()
                    }
                );
                assert!(!unfinished_path(&dest).exists());
            } else {
                assert_eq!(fs::read(&dest).unwrap(), b"previous complete download");
                assert!(unfinished_path(&dest).exists());
            }
            fs::remove_dir_all(root).unwrap();
        }
    }
}

#[cfg(test)]
mod update_metadata_integrity_tests {
    use super::*;

    #[test]
    fn refreshing_requirements_keeps_the_users_ignores() {
        let root = std::env::temp_dir().join(format!("eidos-req-meta-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let inst = eidos_instance::Instance::portable(root.clone());
        inst.create().unwrap();
        fs::create_dir_all(inst.mods_dir().join("M")).unwrap();
        let path = inst.meta_path("M");
        fs::write(
            &path,
            "[General]\nmodid=42\neidosIgnoredRequirements=\"[\\\"skyrimspecialedition:12604\\\"]\"\n",
        )
        .unwrap();
        let snapshot = inst.mod_meta("M");
        let reqs = Requirements::default();
        apply_requirements(&inst, "M", &snapshot, &reqs).unwrap();
        assert_eq!(
            inst.mod_meta("M").ignored_requirements(),
            ["skyrimspecialedition:12604"]
        );
        assert_eq!(
            inst.mod_meta("M").nexus_requirements().as_deref(),
            Some(r#"{"mods":[],"dlc":[]}"#)
        );
        // A folder replaced by another mod is left alone.
        fs::write(&path, "[General]\nmodid=43\n").unwrap();
        apply_requirements(&inst, "M", &snapshot, &reqs).unwrap();
        assert!(inst.mod_meta("M").nexus_requirements().is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_network_reply_preserves_newer_edits_and_refuses_a_replaced_mod() {
        let root = std::env::temp_dir().join(format!("eidos-update-meta-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let inst = eidos_instance::Instance::portable(root.clone());
        inst.create().unwrap();
        fs::create_dir_all(inst.mods_dir().join("Personal")).unwrap();
        let path = inst.meta_path("Personal");
        fs::write(&path, "[General]\nmodid=42\nversion=1.0\nnotes=before\n").unwrap();
        let snapshot = inst.mod_meta("Personal");
        let remote = RemoteMod::from_payload(
            &serde_json::json!({"mod_id":42,"version":"2.0","available":true,"contains_adult_content":false}),
            AdultPolicy::Unknown,
        );
        // The user edits the same metadata while the remote request is outstanding.
        let mut current = inst.mod_meta("Personal");
        current.set_notes("edited during download");
        current.set_ini_tweaks(&["personal.ini".into()]);
        current.write(&path).unwrap();
        apply_mod_update(&inst, "Personal", &snapshot, &remote, None, 123)
            .unwrap()
            .unwrap();
        let saved = inst.mod_meta("Personal");
        assert_eq!(saved.notes().as_deref(), Some("edited during download"));
        assert_eq!(saved.ini_tweaks(), &["personal.ini"]);
        assert_eq!(saved.newest_version().as_deref(), Some("2.0"));
        let lock = inst.try_lock("synthetic metadata editor").unwrap();
        std::thread::scope(|scope| {
            let error = scope
                .spawn(|| {
                    apply_mod_update(&inst, "Personal", &snapshot, &remote, None, 124).unwrap_err()
                })
                .join()
                .unwrap();
            assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
        });
        drop(lock);
        let replacement = "[General]\nmodid=99\nversion=3.0\nnotes=replacement\n";
        fs::write(&path, replacement).unwrap();
        assert!(
            apply_mod_update(&inst, "Personal", &snapshot, &remote, None, 124)
                .unwrap()
                .is_none()
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), replacement);
        fs::write(&path, [0xff, 0xfe]).unwrap();
        assert!(apply_mod_update(&inst, "Personal", &snapshot, &remote, None, 125).is_err());
        assert_eq!(fs::read(&path).unwrap(), [0xff, 0xfe]);
        fs::remove_dir_all(root).unwrap();
    }

    fn meta(text: &str) -> eidos_instance::ModMeta {
        let dir = std::env::temp_dir().join(format!(
            "eidos-file-ids-{}-{}",
            std::process::id(),
            text.len()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("meta.ini");
        fs::write(&path, text).unwrap();
        let m = eidos_instance::ModMeta::read(&path);
        fs::remove_dir_all(dir).unwrap();
        m
    }

    #[test]
    fn the_file_list_is_fetched_only_for_a_version_mismatch_with_known_files() {
        assert!(file_ids_to_resolve(
            &meta("[General]\nmodid=42\nversion=1.0\nfileID=101\n"),
            42,
            "1.0"
        )
        .is_empty());
        assert_eq!(
            file_ids_to_resolve(
                &meta("[General]\nmodid=42\nversion=1.0\nfileID=101\n"),
                42,
                "1.2"
            ),
            [101]
        );
        assert!(
            file_ids_to_resolve(&meta("[General]\nmodid=42\nversion=1.0\n"), 42, "1.2").is_empty()
        );
        let merged = "[General]\nmodid=42\nversion=0.9\n[installedFiles]\n1\\modid=42\n1\\fileid=201\n2\\modid=77\n2\\fileid=5\nsize=2\n";
        assert_eq!(file_ids_to_resolve(&meta(merged), 42, "1.2"), [201]);
    }

    #[test]
    fn a_file_verdict_sets_newest_version_and_file_status() {
        let root =
            std::env::temp_dir().join(format!("eidos-update-verdict-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let inst = eidos_instance::Instance::portable(root.clone());
        inst.create().unwrap();
        fs::create_dir_all(inst.mods_dir().join("Personal")).unwrap();
        let path = inst.meta_path("Personal");
        fs::write(&path, "[General]\nmodid=42\nversion=0.9\n").unwrap();
        let snapshot = inst.mod_meta("Personal");
        let remote = RemoteMod::from_payload(
            &serde_json::json!({"mod_id":42,"version":"1.2","available":true,"contains_adult_content":false}),
            AdultPolicy::Unknown,
        );
        let verdict = FileVerdict {
            newest: "0.9".into(),
            status: 3,
            successor: None,
        };
        apply_mod_update(&inst, "Personal", &snapshot, &remote, Some(&verdict), 1)
            .unwrap()
            .unwrap();
        let saved = inst.mod_meta("Personal");
        assert_eq!(saved.newest_version().as_deref(), Some("0.9"));
        assert!(!saved.update_available());
        assert!(fs::read_to_string(&path)
            .unwrap()
            .contains("nexusFileStatus=3"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn each_mod_is_checked_on_its_own_domain_and_an_unknown_game_costs_no_request() {
        let root = std::env::temp_dir().join(format!("eidos-update-domain-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let inst = eidos_instance::Instance::portable(root.clone());
        inst.create().unwrap();
        let add = |name: &str, meta: &str| {
            fs::create_dir_all(inst.mods_dir().join(name)).unwrap();
            fs::write(inst.meta_path(name), meta).unwrap();
            inst.register_installed_mod(name).unwrap();
        };
        // Checked a moment ago, so only the "updated this month" list can send it.
        let now = oauth::now_unix();
        add(
            "Nehrim Mod",
            &format!("[General]\ngameName=Nehrim\nmodid=5\nlastNexusUpdate={now}\n"),
        );
        // A spent budget refuses any request before it is sent: nothing here
        // can reach the network.
        let nexus = Nexus::with_bearer("synthetic");
        nexus.limits.set(RateLimits {
            hourly_remaining: Some(0),
            hourly_reset: Some(next_hour_utc(now)),
            ..Default::default()
        });
        let enderal = eidos_gamedef::GameDef::for_id("enderalse").unwrap();

        let r = check_updates(&nexus, &inst, enderal).unwrap();
        assert_eq!(
            r.failures,
            [(
                "Nehrim Mod".to_string(),
                "its gameName 'Nehrim' names no game Eidos knows, so its Nexus page cannot be found"
                    .to_string()
            )]
        );
        // The spent budget stopped the two account lists read before the loop:
        // a budget state, not an account error. So `rate_limited` says nothing
        // about the mods below; which of them were reached does.
        assert!(r.rate_limited && r.account_sync_error.is_none());

        add(
            "Sse Mod",
            &format!("[General]\ngameName=SkyrimSE\nmodid=6\nlastNexusUpdate={now}\n"),
        );
        add("Late Nehrim Mod", "[General]\ngameName=Nehrim\nmodid=7\n");
        let r = check_updates(&nexus, &inst, enderal).unwrap();
        assert!(r.rate_limited);
        assert_eq!(
            r.failures.len(),
            1,
            "the SkyrimSE mod needed its domain's list, so the check stopped there"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
