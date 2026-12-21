# Static NIF preview helper

Build with a C++17 compiler and CMake 3.20 or newer on Linux. Python 3 is needed only for tests. No system installation, asset downloads, Rust dependency or graphics library is required.

```sh
cmake -S crates/eidos-nif-preview -B /tmp/eidos-nif-build -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=ON
cmake --build /tmp/eidos-nif-build --parallel 2
ctest --test-dir /tmp/eidos-nif-build --output-on-failure
/tmp/eidos-nif-build/eidos-nif-preview input.nif
```

For the GUI, keep `eidos-nif-preview` beside `eidos-gui` or add its absolute
directory to `PATH`. `just build` and release packaging do this automatically.
For direct GUI tests, use
`PATH=/tmp/eidos-nif-build:$PATH cargo test -p eidos-gui -- --test-threads=1`.

The GUI provides orbit, tilt, zoom and wireframe controls. It loads diffuse
textures from the current loose/archive winners after archive analysis completes;
missing, changed or uncertain providers are reported in the preview. Reopen the
model after refreshing providers. Rendering is a 640×420 orthographic static
view with approximate lighting, alpha testing and blending, not an engine shader
or animation preview. Blending follows the `NiAlphaProperty` source and
destination factors for alpha blending (SRC_ALPHA/INV_SRC_ALPHA), additive glows
(SRC_ALPHA/ONE and ONE/ONE) and multiply cards (ZERO/SRC_COLOR and
DEST_COLOR/ZERO). Any other pair is drawn with alpha blending and a warning. A
blended pixel whose alpha is 0 is not drawn, whatever the factors. Normal maps
and material effects are not evaluated. At most 64 textures (diffuse first, then
Fallout 4 palette gradients) are attempted, within 256 MiB of input and 64 MiB
of decoded pixels. Each texture is drawn from its first mip of at most 1024
pixels when the file has one, so a 4K texture with a mip chain takes 4 MiB of
that budget. A texture whose smallest mip is still larger than 4096 pixels is
reported unsupported. Cube/array diffuse textures are unsupported.

The GUI looks up slot 0 under `textures/`, lowercase, with `/` separators. A path
without a `textures` folder gets `textures/` in front (`Clutter\Bucket.dds`), and a
path with one is cut to its first `textures` folder (`Data\Textures\a.dds`,
`C:\Games\Oblivion\Data\Textures\a.dds`). Any other extension is replaced by
`.dds`, because only DDS is decoded and the engines load the `.dds` of a `.tga`
or `.bmp` name. Paths with `..` or a drive letter left after the cut, or with a
leading `/` and no `textures` folder, are rejected with a warning. For Fallout 4
the GUI also reads the BGSM or BGEM file named in `material.file`, looked up the
same way under `materials/` (the extension is kept; at most 64 files, 64 KiB
each, BGSM/BGEM versions 1 and 2). Its first texture replaces slot 0. Its
two-sided flag can set `double_sided`, but never clears it. A missing or
unreadable material leaves the NIF slot 0 and alpha settings in place with a
warning; a material that blends with a factor above 10 is unreadable. A
material whose first texture is empty also keeps the NIF slot 0, with no
warning. The material's alpha test (byte 42) turns the test on, or replaces the
NIF's test, with function greater and the material's reference (byte 41), as
OpenMW and NifSkope apply it. Vanilla `meshes/scol/` files set the test in the
NIF with function always (2617 shapes), with the material's reference in 40 of
40 sampled shapes. The material's alpha blend (byte 32) turns blending on with
its factors (bytes 33 and 37) when the NIF shape does not blend; a shape that
blends keeps its own factors, and factor pairs outside the ones listed above get
the same warning as in a NIF. The material never turns off a test or blend the
NIF sets. In vanilla Fallout 4 this adds a cut-out to 10721 shapes in 6634
files, such as the catwalk grating of `indcat1way01_norails_colfix.nif`, and
blending to 733 shapes in 712 files. A shape that blends and still has no
texture, such as BGEM glass with an empty first string, takes the material alpha
(byte 28) clamped to 0..1: the counter glass of `workshopvendorcounterbar03.nif`
(`genericexteriorglass01.bgem`) is drawn at 0.6 and shows the shelves behind it.
Neon and glow cards get their color from the BGEM base color, which is not read,
so they stay grey. A BGSM with GrayscaleToPaletteColor (byte 62) colors its
diffuse through the gradient in its fourth texture slot, as NifSkope does: the
texel's green picks the gradient column and the material's palette scale (the
float 5 bytes before the end of the file) picks the row, clamped to the edges.
The gradient path is keyed like slot 0. The texel alpha is kept, so the alpha
test and blending do not change. In vanilla Fallout 4 about 5400 shapes in about
3620 files use one, such as the brick of `bldgmetal2story1x1cornercoma.nif`
(`bricksfactory01.bgsm`, `Bricks01Grad01.dds` at scale 0.35). A missing gradient
leaves the diffuse drawn as stored, with the missing-texture warning, and a
gradient path that cannot be keyed drops only the palette, with a warning.
Vertex color does not shift the row (NifSkope subtracts 1 minus vertex red from
the scale). BGEM palettes and palette shapes without a material file are not
shown. UV transforms, the material alpha of textured shapes and the other
texture slots of the material are not applied.

`nif-preview-fixtures output-directory` creates synthetic files for Skyrim LE, Skyrim SE, Fallout 3, Fallout 4 and Oblivion; New Vegas uses the Fallout 3 header values. They contain a triangle and synthetic texture and material references, with no redistributed game content. Tests assert fixed world-space coordinates, rather than merely round-tripping parser output. One valid file per game is checked in under `tests/fixtures/`: the generator must reproduce it byte for byte, and the helper output for it must equal `crates/eidos-gui/tests/fixtures/nif_render_<game>.json`. For the Oblivion valid, embedded-texture and strips fixtures, the test also adds up block lengths computed from nif.xml field rules and requires the sum to match the file length, a check that shares no code with nifly.

## Protocol version 2

The sole argument is an input file path. It must be a regular file, not a symlink. The helper reads it once, checks size/change metadata, opens no referenced textures, and writes one UTF-8 JSON object to stdout only after complete success. Exit 0 indicates complete output; nonzero indicates failure with a short reason on stderr. The caller must reject nonzero exits, signals, invalid JSON and missing output. CPU-limit termination may have no stderr. Apply a 15-second wall timeout and capture stdout up to 64 MiB plus a byte to detect overflow. The input should be a private temporary file populated from the already validated archive/loose byte source.

The GUI accepts only `version` 2. A protocol 1 helper left on `PATH` by an older Eidos build makes every preview fail with a message saying the helper does not match this Eidos build; install both from the same release, or rebuild the helper.

```json
{
  "version": 2,
  "nif_version": "20.2.0.7",
  "user_version": 12,
  "stream_version": 83,
  "bounds": {"min": [8,22,30], "max": [10,24,30]},
  "meshes": [{
    "block": 4,
    "name": "Synthetic triangle",
    "block_type": "NiTriShape",
    "positions": [[10,22,30], [10,24,30], [8,22,30]],
    "normals": [[0,0,1], [0,0,1], [0,0,1]],
    "uvs": [[0,0], [1,0], [0,1]],
    "alphas": [],
    "triangles": [[0,1,2]],
    "material": {
      "shader": "BSLightingShaderProperty",
      "file": "",
      "textures": ["textures\\synthetic\\diffuse.dds", "textures\\synthetic\\normal.dds"],
      "alpha": 0.5,
      "double_sided": true,
      "alpha_flags": 4845,
      "alpha_threshold": 42
    }
  }],
  "warnings": []
}
```

`nif_version`, `user_version` and `stream_version` are the values in the file header. The helper reads them from the raw bytes before nifly parses the header, and the GUI checks the same list:

| Game | `nif_version` | `user_version` | `stream_version` |
|---|---|---:|---|
| Oblivion | 20.0.0.4 | 10 or 11 | 11 |
| Oblivion | 20.0.0.5 | 11 | 11 |
| Fallout 3, New Vegas | 20.2.0.7 | 11 | 14 to 34 |
| Skyrim LE | 20.2.0.7 | 12 | 83 |
| Skyrim SE | 20.2.0.7 | 12 | 100 |
| Fallout 4 | 20.2.0.7 | 12 | 130 |

Any other version fails with a message that names the value found and lists the supported ones. This covers Morrowind (4.0.0.2), Oblivion 10.x files, 20.0.0.5 with user version 10, Fallout 4 development streams 131 to 139, Fallout 76 (stream 155) and Starfield (streams 172 to 175). Big-endian files fail with `unsupported NIF endian`.

Meshes retain file/scene traversal order. `block_type` is one of `NiTriShape`, `NiTriStrips`, `BSTriShape`, `BSSegmentedTriShape`, `BSSubIndexTriShape` and `BSMeshLODTriShape`; the GUI rejects any other name, so this list and the allowlist in `crates/eidos-gui/src/nif_render.rs` change together. Strips are returned as a triangle list. Triangle indices are zero-based within each mesh. Positions and normals are in NIF world coordinates, with parent transforms composed in order. Normals use inverse transpose and normalization; mirrored transforms swap the second and third triangle indices. Missing normals are area-weighted from triangles, with a visible warning; unused or degenerate vertices fall back to +Z with another warning. UVs retain NIF orientation with the shader's UV scale/offset applied; only Skyrim and Fallout 4 shaders store them. A stored UV value that is NaN, infinite or beyond 1e9 in magnitude is set to 0 before the scale and offset, and the shape gets the warning `<count> of <total> UV values were not finite or beyond 1e9 and were replaced with 0`. Vanilla meshes hold such values on a few drawn vertices, for example NaN V values in Skyrim `whclancruelsea.nif`, NaN half floats in Fallout 4 `housekgrndaddongarage01.nif` and values from 6e13 to 1e34 in Oblivion; the other value of the pair is kept. Missing UVs produce `[]`. No texture is resolved by the helper.

`alphas` holds one vertex alpha per position, or `[]`. Only Fallout 3 and New Vegas shapes fill it, and only when the shader sets the Vertex_Alpha flag (bit 3 of shader flags 1) and the geometry data stores one vertex color per vertex. Each value is the alpha of that vertex color clamped to 0..1, and NaN becomes 1: 12 vanilla files of these two games store NaN or 1e31 there. Skyrim, Fallout 4 and Oblivion shapes always return `[]`. The GUI rejects a non-empty list whose length differs from `positions`, or a value outside 0..1. It multiplies the interpolated vertex alpha into the pixel alpha, which only the alpha test and blending use. The untextured shadow and grime cards of these games, such as block 26 of Fallout 3 `diner01.nif`, then fade out instead of drawing as pale opaque slabs. Vertex color RGB is not returned, so a card whose vertex colors are black draws as translucent grey.

`material.shader` is the class name of the shape's shader. Skyrim and Fallout 4 shapes name it through their shader reference. Fallout 3, New Vegas and Oblivion shapes keep every property in one list; the helper takes the first shader property there other than `NiMaterialProperty`, else the `NiMaterialProperty`, so Oblivion shapes report `NiMaterialProperty`, or `""` without one.

Slot 0 of `material.textures` is the diffuse texture for every game. The helper fills the list from the first source that applies, in this order:

1. A shader with a texture set: `BSLightingShaderProperty` (Skyrim, Fallout 4), `BSShaderPPLightingProperty` or `Lighting30ShaderProperty` (Fallout 3, New Vegas). Every slot is returned in file order, at most 16. The GUI uses only slot 0.
2. `BSEffectShaderProperty`: its source texture.
3. `BSShaderNoLightingProperty` (Fallout 3, New Vegas): its base texture. Whether the engine treats it as a diffuse has not been checked on game files.
4. An `NiTexturingProperty` with a base texture (Oblivion): the file name of its `NiSourceTexture`. A texture embedded in the NIF as `NiPixelData` is not shown; the list is `[]` and the warning is `embedded texture is not displayed`.
5. Otherwise `[]`.

Texture strings keep their original spelling, and empty slots stay empty. `material.file` is `""` except in Fallout 4 files, where it holds the shader name when that name ends in `.bgsm` or `.bgem` (ASCII case-insensitive). The GUI then reads that material, as described above.

`alpha` is the `NiMaterialProperty` alpha when the shape has one, else the shader's alpha, else 1. A `BSLightingShaderProperty` alpha (Skyrim, Fallout 4) is returned as stored from 0 to 128, the range nif.xml gives it. The GUI multiplies texture alpha by it and clamps the product to 0..1, so on a shape that blends or alpha-tests a value above 1 keeps more of the texture opaque; on a shape that does neither it changes nothing. Vanilla Fallout 4 stores values above 1 in 450 meshes, up to 128, mostly on decal materials whose BGSM holds the same value. Skyrim SE Creation Club files store 2 on 5 imperial dragon meshes and 1.00000119 on 2 Dwemer puzzle meshes. Other alphas (`NiMaterialProperty`, effect shaders) are used in 0..1; New Vegas `NiMaterialProperty` stores 100, 2 and -0.0033. A finite alpha outside its range is clamped with the warning `material alpha <value> is outside 0..128 and was clamped`, or `0..1` for the other alphas. A NaN or infinite alpha, or one beyond 1e9, is an error. A returned alpha of 0 adds the warning `material alpha is 0; an animation may show this shape`, since the GUI draws nothing for such a shape. Fallout 3 and New Vegas effects store alpha 0 and fade in through controllers, which are not evaluated; all 5 shapes of New Vegas `animobjects/hchamberfx.nif` are like this. `alpha_flags` and `alpha_threshold` are the raw `NiAlphaProperty` values, or 0 without one. Skyrim and Fallout 4 take `double_sided` from the shader flag. Fallout 3, New Vegas and Oblivion take it from the `NiStencilProperty` draw mode (its `drawMode` field up to 20.0.0.5, bits 10 and 11 of its flags later): mode 3 (both faces) and mode 2 (clockwise, back faces only) give `true`, so the preview never culls front faces. Other modes and shapes without a stencil property give `false`. Missing textures are a caller diagnostic. Bounds span the returned world-space positions; `bounds` is `null` when no mesh can be returned. An empty `meshes` array must be displayed as unavailable static geometry, with the warnings retained.

An `NiSwitchNode` shows only the child its `index` names. An `NiLODNode` shows child 0, taken as the full-detail level; that choice has not been checked on game files. A node with more than one child reference adds the warning `only the active switch/LOD child is displayed`, and every shape under the other children is reported with `shape is not in the displayed scene and was skipped`. When the chosen child is empty or the index is out of range, nothing below the node is shown and a warning says so. Graph validation still walks every child, so a cycle or bad reference in an inactive child fails the file.

An object with bit 0 (Hidden) of its flags set is not displayed, and neither is anything below it. A hidden shape adds the warning `hidden shape was skipped`; the shapes below a hidden node are reported with `shape is not in the displayed scene and was skipped`, like the inactive children of a switch. Only the stored flag counts. `NiVisController` is not evaluated, so an object that an animation shows in game stays hidden: 322 of the 509 hidden shapes in vanilla Oblivion, in 28 files, sit under such nodes (gates, magic effects, the se07 altar). Graph validation still walks hidden subtrees, while the transform, geometry and output-limit checks apply only to displayed objects.

An object whose name contains `EditorMarker` (ASCII case-insensitive) is editor-only geometry, such as the `VisibilityEditorMarker:0` boxes around 72 vanilla Fallout 4 plants and trees (`cedar03.nif`, `bramble01.nif`). In vanilla Skyrim SE, Oblivion and Fallout 3 every such name starts with the word; New Vegas adds the `C_EditorMarker01` node and its shape in `nv_drunkwalllean.nif`, which already sit below an `EditorMarker` node. A matching object is left out with everything below it and the warning `editor marker is not displayed`, as NifSkope does by default, unless the file has nothing else to show (see the second walk under "Supported scope and limits"). OpenMW skips markers only when bit 0x20 of `BSXFlags` is set; the helper does not read `BSXFlags`, and what the games do has not been checked.

An object whose own or composed transform has a NaN or infinite component, a scale below 1e-12 in magnitude or a rotation that cannot be inverted is skipped with everything below it. It adds the warning `transform is not finite or has zero scale; this object and everything below it were skipped`, and shapes below it get `shape is not in the displayed scene and was skipped`. In vanilla files these are nodes with a NaN translation or rotation (Skyrim `lightRays` and `AnimObjectR`, Fallout 3 and New Vegas `PipBoyArm`) and objects with scale 0. A finite transform component above 1e9 is still an error. The hidden, marker and transform rules run in that order, before the geometry of the object is read.

## Supported scope and limits

Supported versions are the ones in the table above, little-endian only. Supported blocks:

- Nodes: `NiNode`, `BSFadeNode`, `BSMultiBoundNode`, `BSOrderedNode`, `BSLeafAnimNode`, `BSTreeNode`, `BSValueNode`, `NiBillboardNode`, `NiBSAnimationNode`, `NiSwitchNode`, `NiLODNode`. Apart from the switch and LOD rule, all are drawn as plain nodes; billboards do not turn to face the camera.
- Geometry: `NiTriShape`, `NiTriShapeData`, `NiTriStrips`, `NiTriStripsData`, `BSSegmentedTriShape`, `BSTriShape`, `BSSubIndexTriShape`, `BSMeshLODTriShape`. `BSMeshLODTriShape` returns every triangle it stores.
- Properties: `NiAlphaProperty`, `NiMaterialProperty`, `NiStencilProperty`, `NiTexturingProperty`, `NiSourceTexture`, `BSShaderTextureSet`, `BSLightingShaderProperty`, `BSEffectShaderProperty`, `BSShaderPPLightingProperty`, `Lighting30ShaderProperty`, `BSShaderNoLightingProperty`.

Other blocks are reported by block index/type with `unsupported block skipped` and left out. Oblivion shapes with normal maps usually carry an `NiBinaryExtraData` tangent block, and each one adds this warning. A `BSPackedCombinedSharedGeomDataExtra` block is left out the same way, with `precombined geometry is stored in the plugin's Geometry.csg file, which is not read`. It must stay off the supported list: nifly's parser for it reads vertex and triangle arrays that this block does not store, which shifts every later block.

Files from 20.2.0.5 on (Fallout 3 and later) store the size of every block. Unsupported blocks are skipped by that size, and a supported block must parse to exactly its stored size. Oblivion files (20.0.0.4 and 20.0.0.5) have no block sizes. The helper parses every block in order from one stream with nifly's parser for its type, then drops the blocks outside the list above with the same warning. A block type nifly has no parser for fails the whole file (`files before 20.2.0.5 have no block sizes, so it cannot be skipped`). There is no per-block size check on this path: the footer must end exactly at the end of the file, and that is the only framing check. A nifly parser that reads the wrong number of bytes shifts every later block; the file then usually fails in a later block or at the footer.

On the Oblivion path every registered nifly parser (collision, controllers, particles, `NiPixelData`) runs on untrusted bytes, and some resize a container from a count in the file before reading any element: `NiPixelData` does this with its face count. Fallout 4 `BSTriShape` does the same with its 32-bit triangle count on the sized path, and nifly allocates zero-filled arrays for the stored counts of a precombined shape before any rule runs; the largest vanilla precombined file, `00057127_00078636_oc.nif` with 155 shapes, peaks at about 172 MiB. The 512 MiB address-space limit (`RLIMIT_AS`) and the 10-second CPU limit are what contain these allocations. `tests/test_preview.py` feeds Fallout 4 triangle counts of 0xFFFFFFFF and 80,000,000 and an `NiPixelData` face count of 10,000,000, and expects each to exit nonzero with no output. Do not raise or remove these limits without first bounding those counts in the helper.

Before 20.1.0.3 (Oblivion), names and texture paths are stored inline instead of in the header string table. nifly cuts an inline string at 2048 bytes without reporting it, so the helper rejects any inline string of 2048 bytes or more (`NIF inline string limit is 2047 bytes`).

Shapes outside the displayed scene are reported and skipped. Skinned shapes are skipped with a warning, whether a skin instance, the vertex format or the shader marks them. A Skyrim `BSLightingShaderProperty` shape, a Fallout 4 `BSLightingShaderProperty` shape whose shader name is not a BGSM or BGEM file, or a Fallout 3 or New Vegas `BSShaderPPLightingProperty` or `Lighting30ShaderProperty` shape, with the Refraction flag (bit 15 of shader flags 1) is skipped with `refraction shape is not displayed`: in game it only distorts what lies behind it, so drawing its slot 0 gives an opaque card. In vanilla Skyrim SE that texture is usually a normal map such as `VaporTileNormal_n.dds`, in Fallout 3 and New Vegas usually `FXWHITE.dds` or `FXPartTinyGlowy.dds`. Vanilla Fallout 4 has 179 such shapes in 158 files, none naming a material file; slot 0 is a normal map in 152 of them, most often `SmokeVapor01Tile_n.dds`, as on the booster cards of `handyboosterfx.nif`. A Fallout 4 material file overrides the NIF flags, so a shape that names one is drawn: only one vanilla BGSM, `dlc03_robobrainglasswarp.bgsm`, sets refraction, and its one shape is skinned. `BSEffectShaderProperty` shapes are not checked for this flag. A `BSEffectShaderProperty` shape is skipped with `untextured effect shape uses vertex alpha, which is not displayed; the shape was skipped` when it has no source texture and no Fallout 4 material file, the Vertex_Alpha flag (bit 3 of shader flags 1) is set, the shape has vertex colors, and its `NiAlphaProperty` enables blending or alpha testing. Such a shape gets its opacity from vertex alpha alone, and the helper returns vertex alpha only for Fallout 3 and New Vegas, so it would be drawn as an opaque grey card; the `trailShort` and `Flow` trails of Skyrim `boltprojectile.nif` are examples. A shape whose geometry data link is missing or has the wrong type, that has no vertex data, or that has no triangle list is skipped with a warning, and the rest of the file still renders. Strip triangle counts are computed from the strip lengths and checked against the triangle limit before nifly converts the strips. This helper is a static geometry backend; GUI interaction/rendering is separate.

Fallout 4 precombined meshes (`meshes/precombined/*_oc.nif`, 176,569 files in the vanilla and DLC archives) contain no geometry. Each shape stores Data Size 0 and its vertex and triangle counts, and lists one `BSPackedCombinedSharedGeomDataExtra` block as extra data. That block names the plugin's Geometry.csg file (`Fallout4 - Geometry.csg`, `DLCCoast - Geometry.csg` and so on) by the CRC-32 of its lowercase name without extension, plus an offset. The helper does not read Geometry.csg. Such a shape is skipped with `precombined geometry is stored in the plugin's Geometry.csg file, which is not read; the shape was skipped`, and the file returns no mesh. The warning for the first `BSPackedCombinedSharedGeomDataExtra` block comes first in the file's warnings, or second after a `BSXFlags` block. This rule runs after the skinned rule and before the refraction and effect rules, and the second walk described below does not turn it off. A shape with Data Size 0 and no such block still fails with `BSTriShape declared data size is inconsistent`. Vanilla files were checked; precombined meshes built by mods were not.

The editor marker, refraction and untextured effect rules leave out shapes that the helper could draw. When the first walk of the scene returns no mesh and one of these three rules left something out, the helper drops the warnings of that walk and walks the scene again with all three rules off, so the file still shows those shapes unless another rule skips them. In the second walk each of them adds a warning instead: `the file has no other static geometry, so this editor marker is not hidden`, `the file has no other static geometry, so this refraction shape is displayed` or `the file has no other static geometry, so this untextured effect shape is displayed without its vertex alpha`. A marker shape that also matches the effect rule gets both warnings. Every other skip, such as hidden objects, unusable transforms and skinned shapes, applies in both walks. In vanilla Skyrim SE the second walk shows the 5 markers of `autoloadmarker01.nif`, the untextured effect cards of `marker_arrow.nif` and the `clutter/dummyitems` files, and the refraction shape of Creation Club `obliviongatedoor.nif`.

Not supported:

- Versions outside the table above, such as Morrowind, Oblivion 10.x, Fallout 76 and Starfield files. They are rejected as described above.
- Skinned meshes, animation, bone posing, collision, particles, `NiLines`, `BSDynamicTriShape` and `BSLODTriShape` (Skyrim LE trees).
- Vertex color RGB (reported with a warning), vertex alpha outside Fallout 3 and New Vegas, normal maps, engine shader effects, and sky, tile, tall grass, water and other shader types.
- Textures embedded as `NiPixelData`, and the texture transforms and UV set choice of `NiTexturingProperty`.
- Properties on parent nodes. Gamebryo applies them to the shapes below; the helper reads only the shape's own properties, so a Fallout 3 or Oblivion shape whose properties sit on a parent `NiNode` renders untextured, single-sided, with alpha 1.
- Second UV sets: a `BSTriShape` with a second UV layout is an error, and older geometry shows the first set with a warning.
- Names, texture paths and material paths of displayed shapes that are not UTF-8, such as cp1252 names in Oblivion or Fallout 3 mod meshes. They fail the whole file; node names are not checked.

| Limit | Maximum |
|---|---:|
| Input bytes | 64 MiB |
| Complete stdout JSON | 64 MiB |
| Process address space | 512 MiB |
| CPU time | 10 seconds |
| Blocks / header strings | 20,000 each |
| String / block-type bytes | 4,096 / 128 |
| Inline string bytes (before 20.1.0.3) | 2,047 |
| Root scene depth | 256 edges |
| Returned meshes | 1,024 |
| Returned vertices / triangles | 250,000 / 500,000 |
| Texture slots per material | 16 |
| Absolute position/transform component, UV after scale/offset | 1e9 |

Malformed references, cycles, duplicate parents, a footer root listed twice, incomplete or extra block bytes, invalid indices, inconsistent vertex layouts/sizes (except the precombined shapes above) and nonfinite positions, normals and material values (alpha, UV scale and offset) are errors; bad stored UVs are replaced and objects with unusable transforms are skipped, as described above. A footer root that a node lists as a child is not walked as a root: it is drawn only through that node, so a hidden node or an inactive switch child above it still applies. nif.xml lists a camera among the roots even when it is a child, as in Oblivion `magiceffects/illusion.nif` and Fallout 3 and New Vegas `vatscameras/stationary.nif`. Limits are errors with no partial successful mesh output. The isolated helper and process limits contain parser resource use; they are not a general filesystem/network security sandbox. No files are written by the helper.
