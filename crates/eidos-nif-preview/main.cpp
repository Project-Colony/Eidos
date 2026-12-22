// Eidos static NIF preview helper. See UPSTREAM.md for parser
// provenance/licenses.
#include "Factory.hpp"
#include "Geometry.hpp"
#include "Nodes.hpp"
#include "Shaders.hpp"
#include <cerrno>
#include <cmath>
#include <cstring>
#include <fcntl.h>
#include <functional>
#include <iomanip>
#include <iostream>
#include <locale>
#include <sstream>
#include <stdexcept>
#include <string_view>
#include <strings.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <unistd.h>

using namespace nifly;

namespace {
constexpr size_t NIF_INPUT_LIMIT = 64 * 1024 * 1024;
constexpr size_t MAX_OUTPUT = 64 * 1024 * 1024;
constexpr size_t MAX_VERTICES = 250000;
constexpr size_t MAX_TRIANGLES = 500000;
constexpr size_t MAX_MESHES = 1024;
constexpr uint32_t MAX_BLOCKS = 20000;
constexpr unsigned MAX_DEPTH = 256;

void require(bool condition, const std::string &reason) {
  if (!condition)
    throw std::runtime_error(reason);
}

// Block type names come from the file; keep them printable in error text.
std::string printable(std::string text) {
  for (auto &c : text)
    if (c < 0x20 || c > 0x7e)
      c = '?';
  return text;
}

uint32_t u32_at(const std::string &bytes, size_t offset) {
  uint32_t value;
  std::memcpy(&value, bytes.data() + offset, sizeof value);
  return value;
}

std::string dotted(uint32_t version) {
  return std::to_string(version >> 24) + '.' +
         std::to_string((version >> 16) & 255) + '.' +
         std::to_string((version >> 8) & 255) + '.' +
         std::to_string(version & 255);
}

// Reject unsupported files from the raw header before nifly reads it: nifly
// reads extra header fields for other streams and would misalign the rest.
// Offsets after the version line: file version 1, endian 5, user 6, block
// count 10, stream 14 (all little endian; the helper is Linux-only).
void gate(const std::string &bytes, size_t newline) {
  const std::string supported =
      "; supported: Oblivion 20.0.0.4 and 20.0.0.5, Fallout 3 and New Vegas "
      "20.2.0.7 streams 14 to 34, Skyrim LE and SE streams 83 and 100, "
      "Fallout 4 stream 130";
  auto available = [&](size_t end) {
    require(bytes.size() >= newline + end, "NIF header is truncated");
  };
  available(5);
  const uint32_t file = u32_at(bytes, newline + 1);
  require(file == V20_0_0_4 || file == V20_0_0_5 || file == V20_2_0_7,
          "unsupported NIF version " + dotted(file) +
              (file == V4_0_0_2 ? " (Morrowind)" : "") + supported);
  available(6);
  require(bytes[newline + 5] == 1,
          "unsupported NIF endian; expected little endian");
  available(10);
  const uint32_t user = u32_at(bytes, newline + 6);
  require(file == V20_0_0_4   ? user == 10 || user == 11
          : file == V20_0_0_5 ? user == 11
                              : user == 11 || user == 12,
          "unsupported NIF user version " + std::to_string(user) + " for " +
              dotted(file) + supported);
  available(18);
  const uint32_t stream = u32_at(bytes, newline + 14);
  const NiVersion found(NiFileVersion(file), user, stream);
  require(file != V20_2_0_7 ? stream == 11
          : user == 11      ? stream >= 14 && stream <= 34
                            : stream == 83 || stream == 100 || stream == 130,
          "unsupported NIF stream " + std::to_string(stream) +
              (found.IsFO76() ? " (Fallout 76)"
               : found.IsSF() ? " (Starfield)"
                              : "") +
              supported);
}

void limit(int resource, rlim_t maximum) {
  rlimit current{};
  require(getrlimit(resource, &current) == 0, "cannot read process limits");
  current.rlim_cur = std::min(current.rlim_cur, maximum);
  require(setrlimit(resource, &current) == 0, "cannot set process limits");
}

struct Descriptor {
  int fd;
  ~Descriptor() {
    if (fd >= 0)
      close(fd);
  }
};

std::string read_input(const char *path) {
  Descriptor input{open(path, O_RDONLY | O_CLOEXEC | O_NOFOLLOW | O_NONBLOCK)};
  require(input.fd >= 0, "cannot open input as a regular file");
  struct stat before{}, after{};
  require(fstat(input.fd, &before) == 0 && S_ISREG(before.st_mode),
          "input must be a regular file");
  require(before.st_size >= 0 && uint64_t(before.st_size) <= NIF_INPUT_LIMIT,
          "input limit is 64 MiB");
  std::string bytes(static_cast<size_t>(before.st_size), '\0');
  size_t offset = 0;
  while (offset < bytes.size()) {
    auto count = read(input.fd, bytes.data() + offset, bytes.size() - offset);
    if (count < 0 && errno == EINTR)
      continue;
    require(count > 0, "NIF input changed or could not be read");
    offset += static_cast<size_t>(count);
  }
  char extra;
  require(read(input.fd, &extra, 1) == 0 && fstat(input.fd, &after) == 0,
          "NIF input changed during read");
  require(before.st_size == after.st_size &&
              before.st_mtim.tv_sec == after.st_mtim.tv_sec &&
              before.st_mtim.tv_nsec == after.st_mtim.tv_nsec &&
              before.st_ctim.tv_sec == after.st_ctim.tv_sec &&
              before.st_ctim.tv_nsec == after.st_ctim.tv_nsec,
          "NIF input changed during read");
  return bytes;
}

// Limit each upstream block parser to its declared bytes and throw on short
// reads.
class ReadBuffer : public std::streambuf {
public:
  explicit ReadBuffer(std::string_view bytes) {
    auto begin = const_cast<char *>(bytes.data());
    setg(begin, begin, begin + bytes.size());
  }
  size_t remaining() const { return static_cast<size_t>(egptr() - gptr()); }
};

class JsonBuffer : public std::streambuf {
public:
  std::string bytes;
  std::streamsize xsputn(const char *data, std::streamsize count) override {
    require(count >= 0 &&
                static_cast<size_t>(count) <= MAX_OUTPUT - bytes.size(),
            "JSON output limit is 64 MiB");
    bytes.append(data, static_cast<size_t>(count));
    return count;
  }
  int_type overflow(int_type c) override {
    if (!traits_type::eq_int_type(c, traits_type::eof())) {
      char byte = traits_type::to_char_type(c);
      xsputn(&byte, 1);
    }
    return traits_type::not_eof(c);
  }
};

void string_json(std::ostream &out, const std::string &value) {
  require(value.size() <= 4096, "NIF string limit is 4096 bytes");
  // Validate UTF-8 instead of emitting malformed JSON or changing texture
  // paths.
  for (size_t i = 0; i < value.size();) {
    const auto first = static_cast<unsigned char>(value[i++]);
    if (first < 128)
      continue;
    unsigned count = first >= 0xf0 && first <= 0xf4   ? 3
                     : first >= 0xe0 && first <= 0xef ? 2
                     : first >= 0xc2 && first <= 0xdf ? 1
                                                      : 0;
    require(count > 0 && count <= value.size() - i,
            "NIF string is not valid UTF-8");
    unsigned code = first & ((1u << (6 - count)) - 1);
    for (unsigned j = 0; j < count; ++j) {
      const auto next = static_cast<unsigned char>(value[i++]);
      require((next & 0xc0) == 0x80, "NIF string is not valid UTF-8");
      code = (code << 6) | (next & 0x3f);
    }
    require(code >= (count == 1   ? 0x80u
                     : count == 2 ? 0x800u
                                  : 0x10000u) &&
                code <= 0x10ffff && !(code >= 0xd800 && code <= 0xdfff),
            "NIF string is not valid UTF-8");
  }
  out << '"';
  constexpr char hex[] = "0123456789abcdef";
  for (unsigned char c : value) {
    if (c == '"' || c == '\\')
      out << '\\' << char(c);
    else if (c < 0x20)
      out << "\\u00" << hex[c >> 4] << hex[c & 15];
    else
      out << char(c);
  }
  out << '"';
}

void finite(float value) {
  require(std::isfinite(value), "geometry and materials must be finite");
  require(std::abs(value) <= 1e9f, "geometry component limit is 1e9");
}
void finite(const Vector3 &v) {
  finite(v.x);
  finite(v.y);
  finite(v.z);
}
void vector_json(std::ostream &out, const Vector3 &v) {
  finite(v);
  out << '[' << v.x << ',' << v.y << ',' << v.z << ']';
}

bool finite_vector(const Vector3 &v) {
  return std::isfinite(v.x) && std::isfinite(v.y) && std::isfinite(v.z);
}

Vector3 normalized(Vector3 normal) {
  // Only the direction is kept: generated normals are area sums that pass
  // 1e9 on large terrain triangles.
  require(finite_vector(normal), "geometry and materials must be finite");
  double length =
      std::hypot(double(normal.x), double(normal.y), double(normal.z));
  require(length > 1e-20, "zero or degenerate normal");
  return Vector3(float(normal.x / length), float(normal.y / length),
                 float(normal.z / length));
}

// Finite, with a nonzero scale and an invertible rotation.
bool usable(const MatTransform &t) {
  Matrix3 inverse;
  return std::isfinite(t.scale) && std::abs(t.scale) >= 1e-12f &&
         finite_vector(t.translation) && finite_vector(t.rotation[0]) &&
         finite_vector(t.rotation[1]) && finite_vector(t.rotation[2]) &&
         t.rotation.Invert(&inverse);
}

Matrix3 normal_matrix(const MatTransform &transform) {
  finite(transform.translation);
  finite(transform.scale);
  for (int i = 0; i < 3; ++i)
    finite(transform.rotation[i]);
  Matrix3 inverse;
  require(std::abs(transform.scale) >= 1e-12f &&
              transform.rotation.Invert(&inverse),
          "singular transform is unsupported");
  auto result = inverse.Transpose();
  for (int i = 0; i < 3; ++i)
    result[i] *= 1.0f / transform.scale;
  return result;
}

std::string vertex_description(VertexDesc description, NiHeader &header) {
  std::ostringstream bytes;
  NiOStream output(&bytes, &header);
  NiStreamReversible stream(nullptr, &output,
                            NiStreamReversible::Mode::Writing);
  description.Sync(stream);
  return bytes.str();
}

struct Scene {
  NiHeader header;
  std::vector<std::unique_ptr<NiObject>> blocks;
  std::vector<std::string> types;
  std::vector<std::string> warnings;

  void warning(uint32_t id, const std::string &reason) {
    warnings.push_back("Block " + std::to_string(id) + " (" + types[id] +
                       "): " + reason);
  }

  void load(uint32_t id, NiFactory &factory, NiIStream &stream) {
    try {
      blocks[id] = factory.Load(stream);
    } catch (const std::bad_alloc &) {
      throw;
    } catch (const std::exception &error) {
      throw std::runtime_error("NIF block " + std::to_string(id) + " (" +
                               printable(types[id]) +
                               ") is malformed: " + error.what());
    }
  }

  void parse(const std::string &bytes) {
    const auto newline = bytes.find('\n');
    require(newline != std::string::npos && newline < 128,
            "NIF header is truncated");
    gate(bytes, newline);
    ReadBuffer headerBuffer(bytes);
    std::istream input(&headerBuffer);
    input.exceptions(std::ios::failbit | std::ios::badbit);
    NiIStream stream(&input, &header);
    header.Get(stream);
    auto version = header.GetVersion();
    // The text line can override the binary version, so compare with the gate.
    require(header.IsValid() &&
                uint32_t(version.File()) == u32_at(bytes, newline + 1) &&
                version.User() == u32_at(bytes, newline + 6) &&
                version.Stream() == u32_at(bytes, newline + 14),
            "malformed NIF header");
    auto count = header.GetNumBlocks();
    require(count > 0 && count <= MAX_BLOCKS, "NIF block limit is 20000");
    require(header.GetStringCount() <= MAX_BLOCKS,
            "NIF string count limit is 20000");
    for (uint32_t i = 0; i < header.GetStringCount(); ++i)
      require(header.GetStringById(i).size() <= 4096,
              "NIF string limit is 4096 bytes");
    blocks.resize(count);
    types.resize(count);
    header.SetBlockReference(&blocks);
    size_t offset = bytes.size() - headerBuffer.remaining();
    // The shape types here must match the block_type allowlist in
    // crates/eidos-gui/src/nif_render.rs.
    const std::set<std::string> supported{"NiNode",
                                          "BSFadeNode",
                                          "BSMultiBoundNode",
                                          "BSOrderedNode",
                                          "BSLeafAnimNode",
                                          "BSTreeNode",
                                          "BSValueNode",
                                          "NiBillboardNode",
                                          "NiBSAnimationNode",
                                          "NiSwitchNode",
                                          "NiLODNode",
                                          "NiTriShape",
                                          "NiTriShapeData",
                                          "NiTriStrips",
                                          "NiTriStripsData",
                                          "BSSegmentedTriShape",
                                          "BSTriShape",
                                          "BSSubIndexTriShape",
                                          "BSMeshLODTriShape",
                                          "NiAlphaProperty",
                                          "NiMaterialProperty",
                                          "NiStencilProperty",
                                          "NiTexturingProperty",
                                          "NiSourceTexture",
                                          "BSShaderTextureSet",
                                          "BSLightingShaderProperty",
                                          "BSEffectShaderProperty",
                                          "BSShaderPPLightingProperty",
                                          "Lighting30ShaderProperty",
                                          "BSShaderNoLightingProperty"};
    // Files before 20.2.0.5 have no block sizes: every block is parsed in
    // order from one stream, and the footer check is the only framing check.
    const bool sized = version.File() >= V20_2_0_5;
    ReadBuffer rest(std::string_view(bytes).substr(offset));
    std::istream restInput(&rest);
    restInput.exceptions(std::ios::failbit | std::ios::badbit);
    NiIStream restStream(&restInput, &header);
    for (uint32_t i = 0; i < count; ++i) {
      types[i] = header.GetBlockTypeStringById(i);
      require(types[i].size() <= 128, "NIF block type name limit is 128 bytes");
      auto factory = NiFactoryRegister::Get().GetFactoryByName(types[i]);
      if (!sized) {
        require(factory != nullptr,
                "unsupported NIF block type " + printable(types[i]) +
                    ": files before 20.2.0.5 have no block sizes, so it "
                    "cannot be skipped");
        load(i, *factory, restStream);
      } else {
        const auto size = header.GetBlockSize(i);
        require(size <= bytes.size() - offset, "NIF block is truncated");
        if (supported.count(types[i])) {
          ReadBuffer buffer(std::string_view(bytes).substr(offset, size));
          std::istream blockInput(&buffer);
          blockInput.exceptions(std::ios::failbit | std::ios::badbit);
          NiIStream blockStream(&blockInput, &header);
          require(factory != nullptr, "NIF parser factory is missing");
          load(i, *factory, blockStream);
          require(buffer.remaining() == 0,
                  "NIF block size does not match parsed data");
        }
        offset += size;
      }
      if (!supported.count(types[i])) {
        blocks[i] = std::make_unique<NiUnknown>();
        // Keep this type unparsed: nifly's reader expects vertex and triangle
        // arrays that the shared variant does not store (nif.xml).
        warning(i, types[i] == "BSPackedCombinedSharedGeomDataExtra"
                       ? "precombined geometry is stored in the plugin's "
                         "Geometry.csg file, which is not read"
                       : "unsupported block skipped (animation, skinning, "
                         "collision and other effects are not evaluated)");
      }
    }
    if (!sized)
      offset = bytes.size() - rest.remaining();
    ReadBuffer footerBuffer(std::string_view(bytes).substr(offset));
    std::istream footerInput(&footerBuffer);
    footerInput.exceptions(std::ios::failbit | std::ios::badbit);
    NiIStream footerStream(&footerInput, &header);
    header.GetFooter(footerStream);
    require(footerBuffer.remaining() == 0, "NIF has trailing data");
    require(!header.GetRootBlockIds().empty() &&
                header.GetRootBlockIds().size() <= count,
            "NIF root count is invalid");
    // Before 20.1.0.3 strings are stored inline instead of in the table.
    const bool inlineStrings = version.File() < V20_1_0_3;
    for (uint32_t i = 0; i < count; ++i) {
      std::vector<NiStringRef *> strings;
      blocks[i]->GetStringRefs(strings);
      for (auto ref : strings) {
        if (inlineStrings) {
          // nifly cuts longer inline strings to 2048 bytes without an error.
          require(ref->get().size() < 2048,
                  "NIF inline string limit is 2047 bytes");
          continue;
        }
        require(ref->GetIndex() == NIF_NPOS ||
                    ref->GetIndex() < header.GetStringCount(),
                "NIF string reference is out of bounds");
        ref->get() = header.GetStringById(ref->GetIndex());
      }
      std::set<NiRef *> refs;
      blocks[i]->GetChildRefs(refs);
      for (auto ref : refs)
        require(ref->IsEmpty() || ref->index < count,
                "NIF block reference is out of bounds");
      // SetGeomData ignores data of the wrong type; json() skips such shapes.
      if (auto geometry = dynamic_cast<NiGeometry *>(blocks[i].get()))
        if (auto data = header.GetBlock<NiGeometryData>(geometry->DataRef()))
          geometry->SetGeomData(data);
    }
  }

  // Fallout 3 and Oblivion keep every property in this list; nifly reads it
  // only for stream <= 34, so it is empty for later games.
  template <class T> T *property(NiShape *shape) {
    for (auto &entry : shape->propertyRefs)
      if (auto block = header.GetBlock<T>(entry))
        return block;
    return nullptr;
  }

  NiShader *shader_for(NiShape *shape) {
    auto ref = shape->ShaderPropertyRef();
    if (ref && !ref->IsEmpty()) {
      auto shader = header.GetBlock<NiShader>(ref);
      require(shader || dynamic_cast<NiUnknown *>(blocks[ref->index].get()),
              "NIF shader reference has the wrong type");
      return shader;
    }
    // Same preference as NifFile::GetShader: NiMaterialProperty is the
    // shader only when no other shader property is present.
    for (auto &entry : shape->propertyRefs) {
      auto shader = header.GetBlock<NiShader>(entry);
      if (shader && !dynamic_cast<NiMaterialProperty *>(shader))
        return shader;
    }
    return property<NiMaterialProperty>(shape);
  }

  // Slot 0 is the diffuse texture for every game. Order: texture set, effect
  // source, no-lighting base, NiTexturingProperty base (nifly's
  // GetTextureSlot has no no-lighting branch).
  std::vector<std::string> textures_for(NiShape *shape, NiShader *shader,
                                        uint32_t id) {
    std::vector<std::string> result;
    if (shader && shader->HasTextureSet()) {
      auto textures = header.GetBlock(shader->TextureSetRef());
      require(textures != nullptr,
              "NIF texture set reference has the wrong type");
      require(textures->textures.size() <= 16, "NIF texture slot limit is 16");
      for (auto &texture : textures->textures)
        result.push_back(texture.get());
    } else if (auto effect = dynamic_cast<BSEffectShaderProperty *>(shader)) {
      result.push_back(effect->sourceTexture.get());
    } else if (auto noLighting =
                   dynamic_cast<BSShaderNoLightingProperty *>(shader)) {
      result.push_back(noLighting->baseTexture.get());
    } else if (auto texturing = property<NiTexturingProperty>(shape);
               texturing && texturing->hasBaseTex) {
      if (auto source = header.GetBlock(texturing->baseTex.sourceRef)) {
        if (source->useExternal)
          result.push_back(source->fileName.get());
        else
          warning(id, "embedded texture is not displayed");
      }
    }
    return result;
  }

  bool double_sided(NiShape *shape, NiShader *shader) {
    const auto &version = header.GetVersion();
    if (version.Stream() > 34)
      return shader && shader->IsDoubleSided();
    // Fallout 3 uses that shader bit for refraction tint, and Oblivion has
    // no such bit: the stencil property sets the faces drawn.
    auto stencil = property<NiStencilProperty>(shape);
    if (!stencil)
      return false;
    const uint32_t draw = version.File() <= V20_0_0_5
                              ? stencil->drawMode
                              : (stencil->flags & DRAW_MASK) >> DRAW_POS;
    // DRAW_CW draws only the back faces; showing both is safer than culling
    // the front ones.
    return draw == DRAW_CW || draw == DRAW_BOTH;
  }

  // Fallout 4 names its BGSM or BGEM material file in the shader name.
  std::string material_file(NiShader *shader) {
    if (!shader || header.GetVersion().Stream() != 130)
      return "";
    const auto &name = shader->name.get();
    auto tail = name.substr(name.size() < 5 ? 0 : name.size() - 5);
    for (auto &c : tail)
      if (c >= 'A' && c <= 'Z')
        c = static_cast<char>(c - 'A' + 'a');
    return tail == ".bgsm" || tail == ".bgem" ? name : "";
  }

  // Returns which blocks some node lists as a child.
  std::vector<bool> validate_graph() {
    std::vector<unsigned char> state(blocks.size());
    std::vector<bool> hasParent(blocks.size());
    std::function<void(uint32_t, unsigned)> visit = [&](uint32_t id,
                                                        unsigned depth) {
      require(id < blocks.size(), "NIF scene reference is out of bounds");
      require(depth <= MAX_DEPTH, "NIF scene depth limit is 256");
      require(state[id] != 1, "NIF scene graph contains a cycle");
      if (state[id] == 2)
        return;
      state[id] = 1;
      if (auto node = dynamic_cast<NiNode *>(blocks[id].get())) {
        for (auto child : node->childRefs) {
          if (child.IsEmpty())
            continue;
          require(child.index < blocks.size(),
                  "NIF scene reference is out of bounds");
          require(dynamic_cast<NiAVObject *>(blocks[child.index].get()) ||
                      dynamic_cast<NiUnknown *>(blocks[child.index].get()),
                  "NIF child reference is not a scene object");
          hasParent[child.index] = true;
          visit(child.index, depth + 1);
        }
      }
      state[id] = 2;
    };
    for (uint32_t i = 0; i < blocks.size(); ++i)
      visit(i, 0);
    return hasParent;
  }

  std::string json() {
    const auto hasParent = validate_graph();
    JsonBuffer buffer;
    std::ostream out(&buffer);
    out.exceptions(std::ios::failbit | std::ios::badbit);
    out.imbue(std::locale::classic());
    const auto &version = header.GetVersion();
    out << std::setprecision(9) << "{\"version\":2,\"nif_version\":\""
        << dotted(version.File()) << "\",\"user_version\":" << version.User()
        << ",\"stream_version\":" << version.Stream() << ",\"meshes\":[";
    size_t vertices = 0, triangles = 0, meshes = 0;
    Vector3 minimum, maximum;
    std::vector<bool> seen(blocks.size());
    // Display skips leave out editor markers, refraction shapes and
    // untextured vertex-alpha effect cards. The second walk below turns all
    // three off when the first one returned no mesh.
    bool displaySkips = true;
    size_t displaySkipped = 0;
    // Returns true when the object is left out.
    auto displaySkip = [&](uint32_t id, const char *skipped,
                           const char *shown) {
      if (displaySkips) {
        ++displaySkipped;
        warning(id, skipped);
        return true;
      }
      warning(id, "the file has no other static geometry, so this " +
                      std::string(shown));
      return false;
    };
    std::function<void(uint32_t, const MatTransform &, unsigned)> visit;
    visit = [&](uint32_t id, const MatTransform &parent, unsigned depth) {
      require(id < blocks.size(), "NIF root reference is out of bounds");
      require(depth <= MAX_DEPTH, "NIF scene depth limit is 256");
      require(!seen[id],
              "NIF scene object has multiple parents or duplicate roots");
      seen[id] = true;
      auto object = dynamic_cast<NiAVObject *>(blocks[id].get());
      if (!object) {
        warning(id, "scene object cannot be rendered");
        return;
      }
      // Flags bit 0 is Hidden: nothing at or below it is drawn. Visibility
      // controllers are not evaluated.
      if (object->flags & 1) {
        if (dynamic_cast<NiShape *>(object))
          warning(id, "hidden shape was skipped");
        return;
      }
      // Editor-only geometry, matched anywhere in the name ignoring ASCII
      // case: Fallout 4 also has VisibilityEditorMarker and similar names.
      if (strcasestr(object->name.get().c_str(), "EditorMarker") &&
          displaySkip(id, "editor marker is not displayed",
                      "editor marker is not hidden"))
        return;
      // Animated nodes can store NaN as their static pose, and some objects
      // have scale 0: there is no static position to draw. A local component
      // above 1e9 stays an error even when the composed transform overflows.
      const bool localUsable = usable(object->transform);
      if (localUsable)
        normal_matrix(object->transform);
      auto world = parent.ComposeTransforms(object->transform);
      if (!localUsable || !usable(world)) {
        warning(id, "transform is not finite or has zero scale; this object "
                    "and everything below it were skipped");
        return;
      }
      auto normalTransform = normal_matrix(world);
      if (auto node = dynamic_cast<NiNode *>(object)) {
        if (auto switchNode = dynamic_cast<NiSwitchNode *>(node)) {
          // NiLODNode picks its child at run time; child 0 is taken as the
          // full-detail level (unverified on game files).
          const auto active = node->childRefs.GetBlockRef(
              dynamic_cast<NiLODNode *>(node) ? 0 : switchNode->index);
          if (active == NIF_NPOS) {
            warning(id, "the active switch/LOD child is missing; nothing "
                        "below this node is displayed");
            return;
          }
          if (node->childRefs.GetSize() > 1)
            warning(id, "only the active switch/LOD child is displayed");
          visit(active, world, depth + 1);
          return;
        }
        for (auto child : node->childRefs)
          if (!child.IsEmpty())
            visit(child.index, world, depth + 1);
        return;
      }
      auto shape = dynamic_cast<NiShape *>(object);
      if (!shape) {
        warning(id, "unsupported scene object");
        return;
      }
      auto shader = shader_for(shape);
      if (shape->IsSkinned() || shape->HasSkinInstance() ||
          (shader && shader->IsSkinned())) {
        warning(id, "skinned geometry is unsupported and was skipped");
        return;
      }
      // Fallout 4 precombined shapes store Data Size 0 and no vertices or
      // triangles; the linked extra data block points into Geometry.csg. Not
      // a display skip: the second walk must not draw empty arrays. Runs
      // before the refraction and effect rules, which would report these
      // shapes under another reason, and before the stored-count limits.
      if (auto bs = dynamic_cast<BSTriShape *>(shape); bs && !bs->dataSize)
        for (auto &ref : shape->extraDataRefs)
          if (!ref.IsEmpty() &&
              types[ref.index] == "BSPackedCombinedSharedGeomDataExtra") {
            warning(id, "precombined geometry is stored in the plugin's "
                        "Geometry.csg file, which is not read; the shape was "
                        "skipped");
            return;
          }
      // Bit 15 of shader flags 1 is Refraction: the shape only distorts what
      // lies behind it, so its slot 0 (often a normal map) would be drawn as
      // an opaque card. A Fallout 4 material file overrides the NIF flags, so
      // shapes that name one are left to the material.
      auto bsShader = dynamic_cast<BSShaderProperty *>(shader);
      if (bsShader && (bsShader->shaderFlags1 & SLSF1_REFRACTION) &&
          ((dynamic_cast<BSLightingShaderProperty *>(shader) &&
            material_file(shader).empty()) ||
           dynamic_cast<BSShaderPPLightingProperty *>(shader)) &&
          displaySkip(id, "refraction shape is not displayed",
                      "refraction shape is displayed"))
        return;
      // Untextured effect shapes get their opacity from vertex alpha alone,
      // which is output only for Fallout 3 and New Vegas, so they would be
      // drawn opaque.
      // Fallout 4 BGEM effects take their texture from the material file.
      auto alphaProperty =
          shape->HasAlphaProperty()
              ? header.GetBlock<NiAlphaProperty>(shape->AlphaPropertyRef())
              : property<NiAlphaProperty>(shape);
      auto effect = dynamic_cast<BSEffectShaderProperty *>(shader);
      if (effect && effect->sourceTexture.get().empty() &&
          material_file(shader).empty() && effect->HasVertexAlpha() &&
          shape->HasVertexColors() && alphaProperty &&
          (alphaProperty->flags & 0x201) && // blending or alpha test
          displaySkip(id,
                      "untextured effect shape uses vertex alpha, which is "
                      "not displayed; the shape was skipped",
                      "untextured effect shape is displayed without its "
                      "vertex alpha"))
        return;
      std::vector<Vector3> positions, normals;
      std::vector<Vector2> uvs;
      std::vector<Triangle> indices;
      if (dynamic_cast<NiGeometry *>(shape) && !shape->GetGeomData()) {
        warning(id, "geometry data is missing or has the wrong type; the "
                    "shape was skipped");
        return;
      }
      if (!shape->HasVertices()) {
        warning(id, "shape has no vertex data and was skipped");
        return;
      }
      require(vertices + shape->GetNumVertices() <= MAX_VERTICES,
              "NIF vertex limit is 250000");
      // nifly builds the whole triangle list to count strip triangles, and a
      // 64 MiB file holds about 33 million, so bound them from the lengths.
      auto strips = dynamic_cast<NiTriStripsData *>(shape->GetGeomData());
      size_t bound = 0;
      if (strips && strips->stripsInfo.hasPoints)
        for (auto length : strips->stripsInfo.stripLengths)
          bound += length > 2 ? length - 2 : 0;
      require(triangles + (strips ? bound : shape->GetNumTriangles()) <=
                  MAX_TRIANGLES,
              "NIF triangle limit is 500000");
      if (auto data = shape->GetGeomData()) {
        positions = data->vertices;
        if (shape->HasNormals())
          normals = data->normals;
        if (!data->uvSets.empty())
          uvs = data->uvSets[0];
        if (data->uvSets.size() > 1)
          warning(id, "only the first UV set is displayed");
      } else if (auto bs = dynamic_cast<BSTriShape *>(shape)) {
        require(!bs->HasSecondUVs(),
                "BSTriShape second UV layout is unsupported");
        const uint32_t storedSize = bs->dataSize;
        const auto storedDescription =
            vertex_description(bs->vertexDesc, header);
        require(bs->CalcDataSizes(header.GetVersion()) == int(storedSize),
                "BSTriShape declared data size is inconsistent");
        require(
            storedDescription == vertex_description(bs->vertexDesc, header),
            "BSTriShape vertex description has inconsistent offsets or stride");
        positions = bs->UpdateRawVertices();
        if (shape->HasNormals())
          normals = bs->UpdateRawNormals();
        if (shape->HasUVs())
          uvs = bs->UpdateRawUvs();
        if (bs->particleDataSize)
          warning(id, "particle geometry is not displayed");
      }
      require(positions.size() == shape->GetNumVertices(),
              "NIF vertex count is inconsistent");
      if (!shape->GetTriangles(indices)) {
        warning(id, "geometry has no triangle list and was skipped");
        return;
      }
      require(strips || indices.size() == shape->GetNumTriangles(),
              "NIF triangle count is inconsistent");
      require(normals.empty() || normals.size() == positions.size(),
              "NIF normal count is inconsistent");
      require(uvs.empty() || uvs.size() == positions.size(),
              "NIF UV count is inconsistent");
      for (const auto &p : positions)
        finite(p);
      for (const auto &t : indices)
        require(t.p1 < positions.size() && t.p2 < positions.size() &&
                    t.p3 < positions.size(),
                "NIF triangle index is out of bounds");
      if (indices.empty()) {
        warning(id, "empty geometry was skipped");
        return;
      }
      if (normals.empty()) {
        warning(id, "missing normals were generated from triangle areas");
        normals.resize(positions.size());
        for (const auto &t : indices) {
          auto n = (positions[t.p2] - positions[t.p1])
                       .cross(positions[t.p3] - positions[t.p1]);
          normals[t.p1] += n;
          normals[t.p2] += n;
          normals[t.p3] += n;
        }
        bool fallback = false;
        for (auto &n : normals)
          if (n.IsZero()) {
            n = Vector3(0, 0, 1);
            fallback = true;
          }
        if (fallback)
          warning(id, "unused or degenerate vertices use a +Z fallback normal");
      }
      bool mirrored = (world.rotation.Determinant() < 0) != (world.scale < 0);
      if (mirrored)
        for (auto &t : indices)
          std::swap(t.p2, t.p3);
      for (size_t i = 0; i < positions.size(); ++i) {
        positions[i] = world.ApplyTransform(positions[i]);
        finite(positions[i]);
        normals[i] = normalized(normalTransform * normals[i]);
        if (!vertices && !i)
          minimum = maximum = positions[i];
        for (int axis = 0; axis < 3; ++axis) {
          minimum[axis] = std::min(minimum[axis], positions[i][axis]);
          maximum[axis] = std::max(maximum[axis], positions[i][axis]);
        }
      }
      auto uvScale = shader ? shader->GetUVScale() : Vector2(1, 1);
      auto uvOffset = shader ? shader->GetUVOffset() : Vector2();
      // Shipped meshes store NaN or 6e13 to 1e34 UVs on a few drawn
      // vertices. D3D11 samples a NaN coordinate as 0, and a float past 2^23
      // has no fraction left. A bad shader UV transform stays an error.
      size_t replaced = 0;
      for (auto &uv : uvs) {
        for (float *c : {&uv.u, &uv.v})
          if (!std::isfinite(*c) || std::abs(*c) > 1e9f) {
            *c = 0;
            ++replaced;
          }
        uv.u = uv.u * uvScale.u + uvOffset.u;
        uv.v = uv.v * uvScale.v + uvOffset.v;
        finite(uv.u);
        finite(uv.v);
      }
      if (replaced)
        warning(id, std::to_string(replaced) + " of " +
                        std::to_string(2 * uvs.size()) +
                        " UV values were not finite or beyond 1e9 and were "
                        "replaced with 0");
      // Fallout 3 and New Vegas shadow and grime cards fade by vertex alpha.
      // Vanilla files store NaN and 1e31 there, so clamp instead of failing.
      std::vector<float> alphas;
      auto data = shape->GetGeomData();
      if (header.GetVersion().IsFO3() && shader && shader->HasVertexAlpha() &&
          data && data->HasVertexColors() &&
          data->vertexColors.size() == positions.size())
        for (const auto &color : data->vertexColors)
          alphas.push_back(std::isnan(color.a)
                               ? 1.0f
                               : std::min(std::max(color.a, 0.0f), 1.0f));
      if (shape->HasVertexColors())
        warning(id, "vertex colors are not displayed");
      require(meshes < MAX_MESHES, "NIF mesh limit is 1024");
      if (meshes++)
        out << ',';
      vertices += positions.size();
      triangles += indices.size();
      out << "{\"block\":" << id << ",\"name\":";
      string_json(out, object->name.get());
      out << ",\"block_type\":";
      string_json(out, types[id]);
      out << ",\"positions\":[";
      for (size_t i = 0; i < positions.size(); ++i) {
        if (i)
          out << ',';
        vector_json(out, positions[i]);
      }
      out << "],\"normals\":[";
      for (size_t i = 0; i < normals.size(); ++i) {
        if (i)
          out << ',';
        vector_json(out, normals[i]);
      }
      out << "],\"uvs\":[";
      for (size_t i = 0; i < uvs.size(); ++i) {
        if (i)
          out << ',';
        out << '[' << uvs[i].u << ',' << uvs[i].v << ']';
      }
      out << "],\"alphas\":[";
      for (size_t i = 0; i < alphas.size(); ++i) {
        if (i)
          out << ',';
        out << alphas[i];
      }
      out << "],\"triangles\":[";
      for (size_t i = 0; i < indices.size(); ++i) {
        if (i)
          out << ',';
        const auto &t = indices[i];
        out << '[' << t.p1 << ',' << t.p2 << ',' << t.p3 << ']';
      }
      out << "],\"material\":{\"shader\":";
      string_json(out, shader ? shader->GetBlockName() : "");
      out << ",\"file\":";
      string_json(out, material_file(shader));
      out << ",\"textures\":[";
      const auto textures = textures_for(shape, shader, id);
      for (size_t i = 0; i < textures.size(); ++i) {
        if (i)
          out << ',';
        string_json(out, textures[i]);
      }
      auto material = property<NiMaterialProperty>(shape);
      float alpha = material ? material->GetAlpha()
                    : shader ? shader->GetAlpha()
                             : 1.0f;
      finite(alpha);
      // nif.xml gives lighting shader alpha 0..128: above 1 keeps texture
      // alpha opaque longer, and the GUI clamps the per-pixel product.
      // NiMaterialProperty has no documented range (New Vegas stores 100).
      const bool lighting =
          !material && dynamic_cast<BSLightingShaderProperty *>(shader);
      const float maximum = lighting ? 128.0f : 1.0f;
      if (alpha < 0 || alpha > maximum) {
        std::ostringstream value;
        value.imbue(std::locale::classic());
        value << std::setprecision(9) << alpha;
        warning(id, "material alpha " + value.str() + " is outside 0.." +
                        (lighting ? "128" : "1") + " and was clamped");
        alpha = alpha < 0 ? 0.0f : maximum;
      }
      // Fallout 3 and New Vegas fade such shapes in with controllers.
      if (alpha == 0)
        warning(id, "material alpha is 0; an animation may show this shape");
      require(!shape->HasAlphaProperty() || alphaProperty,
              "NIF alpha property reference has the wrong type");
      out << "],\"alpha\":" << alpha << ",\"double_sided\":"
          << (double_sided(shape, shader) ? "true" : "false")
          << ",\"alpha_flags\":" << (alphaProperty ? alphaProperty->flags : 0)
          << ",\"alpha_threshold\":"
          << (alphaProperty ? unsigned(alphaProperty->threshold) : 0) << "}}";
    };
    MatTransform identity;
    const auto parseWarnings = warnings.size();
    auto walk = [&] {
      for (auto root : header.GetRootBlockIds()) {
        // nif.xml lists a camera among the roots even when it is a child.
        // Such a root is drawn only through its parent, so a hidden node or
        // an inactive switch child above it still applies.
        if (root < blocks.size() && hasParent[root])
          continue;
        visit(root, identity, 0);
      }
      for (uint32_t i = 0; i < blocks.size(); ++i)
        if (!seen[i] && dynamic_cast<NiShape *>(blocks[i].get()))
          warning(i, "shape is not in the displayed scene and was skipped");
    };
    walk();
    // A file whose only displayable shapes fall under a display skip still
    // shows them. A walk that returned no mesh wrote nothing to out and left
    // the counters at 0, so walk again.
    if (!meshes && displaySkipped) {
      warnings.resize(parseWarnings);
      seen.assign(seen.size(), false);
      displaySkips = false;
      walk();
    }
    out << "],\"bounds\":";
    if (meshes) {
      out << "{\"min\":";
      vector_json(out, minimum);
      out << ",\"max\":";
      vector_json(out, maximum);
      out << '}';
    } else
      out << "null";
    out << ",\"warnings\":[";
    for (size_t i = 0; i < warnings.size(); ++i) {
      if (i)
        out << ',';
      string_json(out, warnings[i]);
    }
    out << "]}\n";
    return std::move(buffer.bytes);
  }
};
} // namespace

int main(int argc, char **argv) {
  try {
    require(argc == 2, "usage: eidos-nif-preview input.nif");
    limit(RLIMIT_AS, 512 * 1024 * 1024);
    limit(RLIMIT_CPU, 10);
    limit(RLIMIT_CORE, 0);
    auto bytes = read_input(argv[1]);
    Scene scene;
    scene.parse(bytes);
    auto json = scene.json();
    std::cout.write(json.data(), static_cast<std::streamsize>(json.size()));
    return std::cout ? 0 : 1;
  } catch (const std::bad_alloc &) {
    std::cerr << "NIF preview: memory limit exceeded\n";
  } catch (const std::exception &error) {
    std::cerr << "NIF preview: " << error.what() << '\n';
  }
  return 1;
}
