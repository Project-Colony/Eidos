"""Golden world-space geometry and malformed-input acceptance checks."""
import json
import math
from pathlib import Path
import resource
import subprocess
import struct
import sys
import tempfile

helper, fixture_generator = sys.argv[1:]
executions = 0

def ob_block_size(kind, data, start):
    """Byte length of one Oblivion block (20.0.0.5, user 11, stream 11).

    The field rules come from nif.xml (niftools/nifxml 292bb94), not from nifly,
    so a field nifly drops or adds changes the summed file length. Only the
    block types in ob-valid.nif, ob-embedded.nif and ob-strips.nif are known.
    """
    pos = start
    def take(fmt):
        nonlocal pos
        values = struct.unpack_from("<" + fmt, data, pos)
        pos += struct.calcsize("<" + fmt)
        return values
    def skip(count, item):
        take(f"{count * struct.calcsize('<' + item)}x")
    def counted(item):
        skip(take("I")[0], item)
    def tex_desc():
        if take("iIIIB")[4]:  # source, clamp, filter, UV set, has transform
            take("5fI2f")
    if kind == "NiPixelData":
        # NiPixelFormat since 10.4.0.2, then palette, mipmaps and one byte array.
        take("IBIIBI")
        skip(4, "IIBB")
        _, mipmaps, _ = take("iII")  # palette, mipmaps, bytes per pixel
        skip(mipmaps, "III")
        pixels, faces = take("II")
        skip(pixels * faces, "B")
        return pos - start
    if kind in ("NiTriShapeData", "NiTriStripsData"):
        _, vertices, _, _, has_vertices = take("iHBBB")  # group ID, keep, compress
        skip(vertices if has_vertices else 0, "3f")
        flags, has_normals = take("HB")
        # Normals, plus tangents and bitangents when flag 4096 is set.
        skip(vertices * (3 if flags & 4096 else 1) if has_normals else 0, "3f")
        if take("4fB")[4]:  # bound, has vertex colors
            skip(vertices, "4f")
        skip(vertices * (flags & 63), "2f")  # UV sets
        triangles = take("HiH")[2]  # consistency, additional data, triangle count
        if kind == "NiTriStripsData":
            lengths = take(f"{take('H')[0]}H")
            if take("B")[0]:  # has points
                skip(sum(lengths), "H")
            return pos - start
        if take("IB")[1]:  # triangle points, has triangles
            skip(triangles, "3H")
        for _ in range(take("H")[0]):  # match groups
            skip(take("H")[0], "H")
        return pos - start
    counted("B")  # NiObjectNET: name, extra data list, controller
    counted("i")
    take("i")
    if kind in ("NiNode", "NiTriShape", "NiTriStrips"):
        take("H13f")  # NiAVObject: flags, translation, rotation, scale
        counted("i")  # properties
        take("i")  # collision object
    if kind == "NiNode":
        counted("i")  # children
        counted("i")  # effects
    elif kind in ("NiTriShape", "NiTriStrips"):
        if take("iiB")[2]:  # data, skin instance, material has shader
            counted("B")
            take("i")
    elif kind == "NiSourceTexture":
        # External: name and an unused ref. Embedded: name and the pixel data
        # ref, which nif.xml stores since 10.0.1.4.
        take("B")
        counted("B")
        take("i")
        take("IIIBB")  # format prefs, is static, direct render
    elif kind == "NiTexturingProperty":
        count = take("II")[1]  # apply mode, texture count
        # Base, dark, detail, gloss and glow, then bump (count > 5) and
        # decals 0-3 (count > 6 to 9).
        for slot in range(5 + min(max(count - 5, 0), 5)):
            if take("B")[0]:
                tex_desc()
                if slot == 5:
                    take("6f")  # bump luma scale, offset and matrix
        for _ in range(take("I")[0]):  # shader textures
            if take("B")[0]:
                tex_desc()
                take("I")
    elif kind == "NiMaterialProperty":
        take("14f")  # ambient and diffuse (stream < 26), no emissive mult
    elif kind == "NiAlphaProperty":
        take("HB")
    elif kind == "NiStencilProperty":
        take("B7I")
    else:
        raise AssertionError(f"no nif.xml layout for {kind}")
    return pos - start

def layout(data):
    """Locate synthetic header tables for independent byte-level corruption.

    Oblivion files have no size or string table; their block sizes come from
    ob_block_size and size_table is None.
    """
    pos = data.index(b"\n") + 1
    version, = struct.unpack_from("<I", data, pos)
    pos += 9
    count, stream = struct.unpack_from("<II", data, pos)
    pos += 8
    # nifly reads a fourth export string only for stream 130 (Fallout 4).
    for _ in range(4 if stream == 130 else 3):
        pos += 1 + data[pos]
    types, = struct.unpack_from("<H", data, pos)
    pos += 2
    names = []
    for _ in range(types):
        size, = struct.unpack_from("<I", data, pos)
        pos += 4
        names.append(data[pos:pos+size].decode())
        pos += size
    indices = struct.unpack_from(f"<{count}H", data, pos)
    pos += count * 2
    size_table = sizes = None
    if version >= 0x14020005:
        size_table = pos
        sizes = struct.unpack_from(f"<{count}I", data, pos)
        pos += count * 4
        strings, = struct.unpack_from("<I", data, pos)
        pos += 8
        for _ in range(strings):
            size, = struct.unpack_from("<I", data, pos)
            pos += 4 + size
    groups, = struct.unpack_from("<I", data, pos)
    pos += 4 + groups * 4
    blocks = {}
    for index, kind in enumerate(indices):
        name = names[kind]
        size = ob_block_size(name, data, pos) if sizes is None else sizes[index]
        blocks.setdefault(name, []).append((index, pos, size))
        pos += size
    return blocks, size_table, pos

def splice(data, size_table, block, start, end, new):
    """Replace data[start:end] inside block and fix its size table entry."""
    index, _, size = block
    corrupt = bytearray(data[:start] + new + data[end:])
    if size_table is not None:
        struct.pack_into("<I", corrupt, size_table + index * 4, size - (end - start) + len(new))
    return corrupt

def geometry_data_ref(data, stream, offset):
    """Offset of the data ref in the NiTriShape block at offset (nif.xml)."""
    def u32(at):
        return struct.unpack_from("<I", data, at)[0]
    pos = offset + 4 + (u32(offset) if stream == 11 else 0)  # inline name or string index
    pos += 4 + 4 * u32(pos) + 4  # extra data list, controller
    pos += (2 if stream <= 26 else 4) + 52  # flags, translation, rotation, scale
    if stream <= 34:
        pos += 4 + 4 * u32(pos)  # properties
    return pos + 4  # collision object

def run(path, error=None, memory=None):
    global executions
    executions += 1
    # The helper keeps a lower inherited address-space limit than its own.
    def lower_limit():
        resource.setrlimit(resource.RLIMIT_AS, (memory, resource.getrlimit(resource.RLIMIT_AS)[1]))
    result = subprocess.run([helper, str(path)], capture_output=True, timeout=15,
                            preexec_fn=lower_limit if memory else None)
    if error is not None:
        assert result.returncode != 0, (path, result.stdout[:200])
        assert not result.stdout, (path, "partial JSON on failure")
        assert error in result.stderr.decode(), (path, result.stderr)
        return
    assert result.returncode == 0, (path, result.stderr)
    assert len(result.stdout) <= 64 * 1024 * 1024
    return json.loads(result.stdout)

def skipped(path, warning):
    """The file parses, and its only shape is dropped with this warning."""
    data = run(path)
    assert data["meshes"] == [] and len(data["warnings"]) == 1, (path, data["warnings"])
    assert data["warnings"][0].endswith("): " + warning), (path, data["warnings"])

def near(actual, expected, tolerance=0.01):
    assert len(actual) == len(expected), (actual, expected)
    for a, e in zip(actual, expected):
        if isinstance(e, list):
            near(a, e, tolerance)
        else:
            assert math.isclose(a, e, abs_tol=tolerance), (actual, expected)

with tempfile.TemporaryDirectory(prefix="eidos-nif-tests-") as directory:
    directory = Path(directory)
    subprocess.run([fixture_generator, str(directory)], check=True, timeout=30)
    def write(name, data):
        path = directory / name
        path.write_bytes(data)
        return path
    lighting = "BSLightingShaderProperty"
    games = [("le", "20.2.0.7", 12, 83, "NiTriShape", lighting),
             ("sse", "20.2.0.7", 12, 100, "BSTriShape", lighting),
             ("fo3", "20.2.0.7", 11, 34, "NiTriShape", "BSShaderPPLightingProperty"),
             ("fo4", "20.2.0.7", 12, 130, "BSSubIndexTriShape", lighting),
             ("ob", "20.0.0.5", 11, 11, "NiTriShape", "NiMaterialProperty")]
    diffuse, normal = "textures\\synthetic\\diffuse.dds", "textures\\synthetic\\normal.dds"
    for game, nif_version, user, stream, block_type, shader in games:
        # Fallout 3 and Oblivion keep their properties in the property list.
        property_list = game in ("fo3", "ob")
        data = run(directory / f"{game}-valid.nif")
        assert data["version"] == 2, data["version"]
        assert (data["nif_version"], data["user_version"], data["stream_version"]) == (nif_version, user, stream)
        assert not data["warnings"], data["warnings"]
        mesh, = data["meshes"]
        assert mesh["block_type"] == block_type and mesh["name"] == 'Synthetic "triangle"'
        near(mesh["positions"], [[10,22,30], [10,24,30], [8,22,30]])
        near(mesh["normals"], [[0,0,1]] * 3)
        near(mesh["uvs"], [[0,0], [1,0], [0,1]])
        assert mesh["alphas"] == [], mesh["alphas"]
        assert mesh["triangles"] == [[0,1,2]]
        assert data["bounds"] == {"min":[8,22,30], "max":[10,24,30]}
        material = mesh["material"]
        assert material["shader"] == shader, material
        assert material["file"] == ("materials\\synthetic\\triangle.bgsm" if game == "fo4" else ""), material
        # Oblivion gives only the NiTexturingProperty base texture.
        assert material["textures"][:2] == ([diffuse] if game == "ob" else [diffuse, normal]), material
        assert material["double_sided"] and material["alpha"] == 0.5
        assert material["alpha_flags"] == 4845 and material["alpha_threshold"] == 42
        if not property_list:
            uv_transform = run(directory / f"{game}-uv-transform.nif")["meshes"][0]
            near(uv_transform["uvs"], [[0.25,0.5], [2.25,0.5], [0.25,3.5]])
        # Each stored UV value that is NaN, infinite or beyond 1e9 becomes 0;
        # the other value of its pair is kept.
        bad_uvs = run(directory / f"{game}-bad-uvs.nif")
        near(bad_uvs["meshes"][0]["uvs"], [[0,0.5], [0,0], [0.25,0]])
        warnings = bad_uvs["warnings"]
        assert len(warnings) == 1 and warnings[0].endswith(
            "): 3 of 6 UV values were not finite or beyond 1e9 and were replaced with 0"), warnings
        # BSLightingShaderProperty alpha is kept up to 128 (nif.xml); other
        # alphas are kept in 0..1. A finite alpha outside its range is
        # clamped, and alpha 0 is explained.
        zero = "): material alpha is 0; an animation may show this shape"
        top = 128 if shader == lighting else 1
        outside = f"is outside 0..{top} and was clamped"
        for mode, alpha, expected in [("bad-alpha", min(2, top), [f"): material alpha 2 {outside}"] if top == 1 else []),
                                      ("alpha-129", top, [f"): material alpha 129 {outside}"]),
                                      ("negative-alpha", 0, [f"): material alpha -0.00332409982 {outside}", zero]),
                                      ("zero-alpha", 0, [zero])]:
            clamped = run(directory / f"{game}-{mode}.nif")
            assert clamped["meshes"][0]["material"]["alpha"] == alpha, (mode, clamped["meshes"][0]["material"])
            warnings = clamped["warnings"]
            assert len(warnings) == len(expected), (mode, warnings)
            assert all(w.endswith(e) for w, e in zip(warnings, expected)), (mode, warnings)
        # A switch shows child `index`, an LOD node child 0. The other child
        # holds a second shape, which is reported as hidden.
        hidden = "): shape is not in the displayed scene and was skipped"
        for mode, node in [("switch", "NiSwitchNode"), ("lod", "NiLODNode")]:
            switched = run(directory / f"{game}-{mode}.nif")
            shown, = switched["meshes"]
            assert shown["name"] == 'Synthetic "triangle"', (mode, shown["name"])
            near(shown["positions"], [[10,22,30], [10,24,30], [8,22,30]])
            warnings = switched["warnings"]
            assert len(warnings) == 2 and warnings[1].endswith(hidden), (mode, warnings)
            assert warnings[0].endswith(f"({node}): only the active switch/LOD child is displayed"), warnings
        out_of_range = run(directory / f"{game}-switch-out-of-range.nif")
        warnings = out_of_range["warnings"]
        assert not out_of_range["meshes"] and out_of_range["bounds"] is None
        assert warnings[0].endswith("(NiSwitchNode): the active switch/LOD child is missing; "
                                    "nothing below this node is displayed"), warnings
        assert len(warnings) == 3 and all(w.endswith(hidden) for w in warnings[1:]), warnings
        # Flags bit 0 hides the object and everything below it. The hidden
        # shape has scale 0, which must not be reached.
        hidden_objects = run(directory / f"{game}-hidden.nif")
        assert hidden_objects["meshes"] == data["meshes"], hidden_objects["meshes"]
        assert hidden_objects["bounds"] == data["bounds"], hidden_objects["bounds"]
        warnings = hidden_objects["warnings"]
        assert len(warnings) == 2 and warnings[0].endswith("): hidden shape was skipped"), warnings
        assert warnings[1].endswith(hidden), warnings
        # Listed as a footer root, the shape under the hidden node stays hidden.
        hidden_bytes = (directory / f"{game}-hidden.nif").read_bytes()
        assert struct.unpack_from("<II", hidden_bytes, len(hidden_bytes) - 8) == (1, 0)
        under = int(warnings[1].split()[1])
        listed = hidden_bytes[:-8] + struct.pack("<3I", 2, 0, under)
        assert run(write("mutated.nif", listed)) == hidden_objects, game
        # Editor markers are left out unless nothing else would be shown.
        marked = run(directory / f"{game}-editor-marker.nif")
        assert marked["meshes"] == data["meshes"] and marked["bounds"] == data["bounds"], marked["meshes"]
        warnings = marked["warnings"]
        assert len(warnings) == 1 and warnings[0].endswith("): editor marker is not displayed"), warnings
        # The word can come later in the name, as in Fallout 4 VisibilityEditorMarker boxes.
        visibility = run(directory / f"{game}-visibility-marker.nif")
        assert visibility["meshes"] == data["meshes"] and visibility["bounds"] == data["bounds"], visibility["meshes"]
        warnings = visibility["warnings"]
        assert len(warnings) == 1 and warnings[0].endswith("): editor marker is not displayed"), warnings
        marker_only = run(directory / f"{game}-editor-marker-only.nif")
        assert marker_only["meshes"] == [{**data["meshes"][0], "name": "editormarker"}], marker_only["meshes"]
        assert marker_only["bounds"] == data["bounds"], marker_only["bounds"]
        warnings = marker_only["warnings"]
        assert len(warnings) == 1 and warnings[0].endswith(
            "): the file has no other static geometry, so this editor marker is not hidden"), warnings
        # A far untextured effect card that fades by vertex alpha is skipped.
        # Without the Vertex_Alpha flag, alpha blending or vertex colors, with
        # a source texture or with a Fallout 4 BGEM material, it is drawn.
        if game in ("le", "sse"):
            card = run(directory / f"{game}-effect-vertex-alpha.nif")
            assert card["meshes"] == data["meshes"] and card["bounds"] == data["bounds"], card["meshes"]
            warnings = card["warnings"]
            assert len(warnings) == 1 and warnings[0].endswith(
                f"({block_type}): untextured effect shape uses vertex alpha, which is not displayed; "
                "the shape was skipped"), warnings
        controls = {"le": ["effect-no-vertex-alpha"],
                    "sse": ["effect-no-vertex-alpha", "effect-no-blend", "effect-textured", "effect-no-colors"],
                    "fo4": ["effect-bgem-untextured"]}
        for control in controls.get(game, []):
            shown = run(directory / f"{game}-{control}.nif")
            golden, card = shown["meshes"]
            assert golden == data["meshes"][0] and card["name"] == "Effect card", shown["meshes"]
            assert max(shown["bounds"]["max"]) >= 1000, shown["bounds"]
            assert card["material"]["shader"] == "BSEffectShaderProperty", card["material"]
            source = "textures\\synthetic\\glow.dds" if control == "effect-textured" else ""
            assert card["material"]["textures"] == [source], card["material"]
            bgem = "materials\\synthetic\\trail.bgem" if game == "fo4" else ""
            assert card["material"]["file"] == bgem, card["material"]
        # When the first walk returns no mesh, the second one shows editor
        # markers, effect cards and refraction shapes together; hidden objects
        # stay hidden. With other geometry, both are left out.
        reasons = lambda result: [w.split("): ", 1)[1] for w in result["warnings"]]
        shown_anyway = "the file has no other static geometry, so this "
        if game in ("le", "sse"):
            only = run(directory / f"{game}-marker-effect-only.nif")
            marker, card = only["meshes"]
            assert marker == {**data["meshes"][0], "name": "editormarker"}, marker
            assert card["name"] == "Effect card", card["name"]
            assert card["material"]["shader"] == "BSEffectShaderProperty", card["material"]
            assert max(only["bounds"]["max"]) >= 1000, only["bounds"]
            assert reasons(only) == [shown_anyway + "editor marker is not hidden", "hidden shape was skipped",
                                     shown_anyway + "untextured effect shape is displayed without its vertex alpha",
                                     "vertex colors are not displayed",
                                     "shape is not in the displayed scene and was skipped"], only["warnings"]
            effect_only = run(directory / f"{game}-effect-only.nif")
            assert [m["name"] for m in effect_only["meshes"]] == ["Effect card"], effect_only["meshes"]
            assert reasons(effect_only) == ["hidden shape was skipped",
                                            shown_anyway + "untextured effect shape is displayed without its vertex alpha",
                                            "vertex colors are not displayed"], effect_only["warnings"]
            geometry = run(directory / f"{game}-geometry-marker-effect.nif")
            assert geometry["meshes"] == data["meshes"] and geometry["bounds"] == data["bounds"], geometry["meshes"]
            assert reasons(geometry) == ["editor marker is not displayed",
                                         "untextured effect shape uses vertex alpha, which is not displayed; "
                                         "the shape was skipped"], geometry["warnings"]
        if game in ("le", "sse", "fo3", "fo4"):
            refraction_only = run(directory / f"{game}-refraction-only.nif")
            assert refraction_only["meshes"] == data["meshes"], refraction_only["meshes"]
            assert refraction_only["bounds"] == data["bounds"], refraction_only["bounds"]
            # The Fallout 4 golden shape names a BGSM file, so the flag is
            # left to the material and the shape is drawn in the first walk.
            if game == "fo4":
                assert not any("refraction" in w for w in refraction_only["warnings"]), refraction_only["warnings"]
            else:
                assert reasons(refraction_only) == [shown_anyway + "refraction shape is displayed"], refraction_only["warnings"]
        # Refraction cards are skipped in Skyrim, Fallout 3, New Vegas and, when
        # they name no material file, Fallout 4, for both Fallout 3 shader
        # classes.
        if game != "ob":
            refraction = run(directory / f"{game}-refraction.nif")
            warnings = refraction["warnings"]
            assert refraction["meshes"] == data["meshes"], refraction["meshes"]
            assert refraction["bounds"] == data["bounds"], refraction["bounds"]
            assert len(warnings) == (2 if game == "fo3" else 1), warnings
            assert all(w.endswith("): refraction shape is not displayed") for w in warnings), warnings
        # Fallout 3 and New Vegas return the vertex alpha of a shape whose
        # shader sets Vertex_Alpha, with NaN and 2 as 1 and -1 and -inf as 0.
        # Without the flag, and in Skyrim with the same flag and colors,
        # alphas stay empty.
        vertex_alpha = {"fo3": [("vertex-alpha", [0.25, 1, 1]), ("vertex-alpha-negative", [0, 0.5, 0]),
                                ("vertex-alpha-no-flag", [])],
                        "le": [("vertex-alpha", [])], "sse": [("vertex-alpha", [])]}
        for mode, alphas in vertex_alpha.get(game, []):
            faded = run(directory / f"{game}-{mode}.nif")
            shape, = faded["meshes"]
            assert shape["alphas"] == alphas, (mode, shape["alphas"])
            near(shape["positions"], [[10,22,30], [10,24,30], [8,22,30]])
            assert reasons(faded) == ["vertex colors are not displayed"], (mode, faded["warnings"])
            if game == "fo3":
                assert shape["material"]["shader"] == "BSShaderNoLightingProperty", shape["material"]
                assert shape["material"]["textures"] == [""], shape["material"]
        # A NaN, zero-scale or non-invertible transform, local or composed,
        # skips the object and everything below it. The NaN sits on the parent
        # node of the shape; tiny-composed-scale has usable local scales whose
        # product is below 1e-12.
        transform = " transform is not finite or has zero scale; this object and everything below it were skipped"
        nan = run(directory / f"{game}-nan.nif")
        assert not nan["meshes"] and nan["bounds"] is None
        warnings = nan["warnings"]
        assert len(warnings) == 2 and warnings[0].endswith("(NiNode):" + transform), warnings
        assert warnings[1].endswith(hidden), warnings
        for mode in ["singular", "singular-rotation", "tiny-composed-scale"]:
            skipped(directory / f"{game}-{mode}.nif", transform.lstrip())
        if property_list:
            # Draw mode 1 (counterclockwise only) is one-sided.
            stencil_ccw = run(directory / f"{game}-stencil-ccw.nif")["meshes"][0]["material"]
            assert not stencil_ccw["double_sided"], stencil_ccw
        mirrored = run(directory / f"{game}-mirrored.nif")["meshes"][0]
        near(mirrored["positions"], [[10,22,30], [10,20,30], [12,22,30]])
        near(mirrored["normals"], [[0,0,-1]] * 3)
        assert mirrored["triangles"] == [[0,2,1]]
        shear = run(directory / f"{game}-shear.nif")["meshes"][0]
        near(shear["normals"], [[1/math.sqrt(5),2/math.sqrt(5),0]] * 3)
        # Scaled up so the generated area sums pass 1e9; only their direction counts.
        no_normals = run(directory / f"{game}-no-normals.nif")
        near(no_normals["meshes"][0]["normals"], [[0,0,1]] * 3)
        assert any("normals" in w for w in no_normals["warnings"])
        unsupported = run(directory / f"{game}-unsupported.nif")
        assert len(unsupported["meshes"]) == 1
        assert any("NiIntegerExtraData" in w for w in unsupported["warnings"])
        skinned = run(directory / f"{game}-skinned.nif")
        assert not skinned["meshes"] and skinned["bounds"] is None
        assert any("skinned" in w for w in skinned["warnings"])
        if game in ("fo3", "ob"):
            strips = run(directory / f"{game}-strips.nif")
            mesh, = strips["meshes"]
            assert mesh["block_type"] == "NiTriStrips", mesh["block_type"]
            near(mesh["positions"], [[10,22,30], [10,24,30], [8,22,30], [8,24,30]])
            assert mesh["triangles"] == [[0,1,2], [1,3,2]]
        if game == "fo3":
            # The shader bit that means two-sided on later games is refraction
            # tint here, and this file has no stencil property.
            refraction = run(directory / "fo3-refraction-flag.nif")["meshes"][0]["material"]
            assert not refraction["double_sided"], refraction
            no_lighting = run(directory / "fo3-nolighting.nif")["meshes"][0]["material"]
            assert no_lighting["shader"] == "BSShaderNoLightingProperty", no_lighting
            assert no_lighting["textures"] == [diffuse], no_lighting
            segmented = run(directory / "fo3-segmented.nif")
            assert not segmented["warnings"], segmented["warnings"]
            mesh, = segmented["meshes"]
            assert mesh["block_type"] == "BSSegmentedTriShape", mesh["block_type"]
            near(mesh["positions"], [[10,22,30], [10,24,30], [8,22,30]])
            assert mesh["triangles"] == [[0,1,2]]
            assert mesh["material"]["textures"][:2] == [diffuse, normal], mesh["material"]
        if game == "ob":
            embedded = run(directory / "ob-embedded.nif")
            mesh, = embedded["meshes"]
            assert mesh["material"]["textures"] == [], mesh["material"]
            near(mesh["positions"], [[10,22,30], [10,24,30], [8,22,30]])
            assert embedded["warnings"][-1].endswith("(NiTriShape): embedded texture is not displayed"), embedded
        if game == "fo4":
            effect = run(directory / "fo4-effect.nif")["meshes"][0]["material"]
            assert effect["shader"] == "BSEffectShaderProperty", effect
            assert effect["file"] == "materials\\synthetic\\glow.bgem", effect
            assert effect["textures"] == ["textures\\synthetic\\glow.dds"], effect
            for mode, kind in [("full-precision", "BSSubIndexTriShape"), ("meshlod", "BSMeshLODTriShape")]:
                other = run(directory / f"fo4-{mode}.nif")
                assert not other["warnings"], (mode, other["warnings"])
                mesh, = other["meshes"]
                assert mesh["block_type"] == kind, (mode, mesh["block_type"])
                near(mesh["positions"], [[10,22,30], [10,24,30], [8,22,30]])
        errors = [("bad-index","triangle"), ("nan-position","finite"), ("cycle","cycle"),
                  ("dangling","reference"), ("deep","depth"),
                  ("many-vertices","vertex limit"), ("duplicate-parent","multiple parents"),
                  ("bad-utf8","UTF-8"), ("nan-alpha","finite"),
                  # A local scale above 1e9 fails even though the composed
                  # scale overflows to infinity, which would only be skipped.
                  ("huge-scale","geometry component limit is 1e9")]
        # The stored UV replacement runs before the shader UV transform, so a
        # nonfinite UV scale stays an error.
        if not property_list:
            errors += [("nan-uv-scale","finite")]
        # One Oblivion texture path cannot reach the output limit.
        if game != "ob":
            errors += [("output-limit","JSON output limit")]
        for mode, reason in errors:
            run(directory / f"{game}-{mode}.nif", reason)
        original = (directory / f"{game}-valid.nif").read_bytes()
        blocks, size_table, footer = layout(original)
        if property_list:
            # Draw mode 2 (clockwise only) is shown two-sided, 0 (application
            # default) one-sided. Oblivion ends the stencil block with a u32
            # draw mode; Fallout 3 keeps it in bits 10-11 of the u16 flags,
            # followed by the u32 stencil ref and mask.
            (_, offset, size), = blocks["NiStencilProperty"]
            for draw, expected in [(2, True), (0, False)]:
                corrupt = bytearray(original)
                if game == "ob":
                    struct.pack_into("<I", corrupt, offset + size - 4, draw)
                else:
                    flags, = struct.unpack_from("<H", original, offset + size - 10)
                    struct.pack_into("<H", corrupt, offset + size - 10, flags & ~0x0C00 | draw << 10)
                material = run(write("mutated.nif", corrupt))["meshes"][0]["material"]
                assert material["double_sided"] is expected, (game, draw)
        shape_index, shape_offset, shape_size = blocks[block_type][0]
        mutations = [(footer + 4, 999999, "reference")]
        # Oblivion strings are inline and its blocks have no sizes.
        if size_table is not None:
            mutations += [(shape_offset, 999999, "string reference"),
                          (size_table + shape_index * 4, shape_size + 1, "block size")]
        if game in ("sse", "fo4"):
            # The data size follows a u16 triangle count on SSE and a u32 one on Fallout 4.
            data_size = 112 if game == "sse" else 114
            stored_size, = struct.unpack_from("<I", original, shape_offset + data_size)
            mutations += [(shape_offset + data_size, stored_size + 1, "data size")]
            descriptor_low, = struct.unpack_from("<I", original, shape_offset + 100)
            mutations += [(shape_offset + 100, descriptor_low ^ 1, "vertex description")]
        for offset, value, reason in mutations:
            corrupt = bytearray(original)
            struct.pack_into("<I", corrupt, offset, value)
            run(write("mutated.nif", corrupt), reason)
        # Oblivion magic effects and Fallout 3 VATS cameras list the camera
        # as a second root although it is a child of the first. A root that
        # a node lists as a child is drawn only through that node, in either
        # order. The same root listed twice fails.
        assert struct.unpack_from("<II", original, footer) == (1, 0) and footer + 8 == len(original)
        for roots in [(0, shape_index), (shape_index, 0)]:
            listed = original[:footer] + struct.pack("<3I", 2, *roots)
            assert run(write("mutated.nif", listed)) == data, (game, roots)
        listed = original[:footer] + struct.pack("<3I", 2, 0, 0)
        run(write("mutated.nif", listed), "duplicate roots")
        if block_type == "NiTriShape":
            # A shape without usable geometry is skipped; the file still parses.
            data_ref = geometry_data_ref(original, stream, shape_offset)
            for value in [0, -1]:  # the root NiNode, then no block
                corrupt = bytearray(original)
                struct.pack_into("<i", corrupt, data_ref, value)
                skipped(write("mutated.nif", corrupt),
                        "geometry data is missing or has the wrong type; the shape was skipped")
            geometry = blocks["NiTriShapeData"][0]
            # Group ID, vertex count, keep and compress flags, then has vertices.
            vertices, = struct.unpack_from("<H", original, geometry[1] + 4)
            assert original[geometry[1] + 8] == 1
            no_vertices = splice(original, size_table, geometry, geometry[1] + 8,
                                 geometry[1] + 9 + vertices * 12, b"\x00")
            skipped(write("mutated.nif", no_vertices), "shape has no vertex data and was skipped")
        if game == "fo4":
            # nifly sizes the triangle list from the u32 count before reading it,
            # even when the data size is 0 and no triangle follows. Only the
            # process limits stop these; the helper must still fail cleanly.
            for count in [0xFFFFFFFF, 80_000_000]:
                corrupt = bytearray(original[:shape_offset + 118] + original[shape_offset + shape_size:])
                struct.pack_into("<I", corrupt, shape_offset + 108, count)
                struct.pack_into("<I", corrupt, shape_offset + 114, 0)
                struct.pack_into("<I", corrupt, size_table + shape_index * 4, 118)
                run(write("mutated.nif", corrupt), "NIF preview")
            # Precombined shapes store Data Size 0 and point into the plugin's
            # Geometry.csg through a BSPackedCombinedSharedGeomDataExtra block.
            reason = "precombined geometry is stored in the plugin's Geometry.csg file, which is not read"
            precombined = (directory / "fo4-precombined.nif").read_bytes()
            pc_blocks, pc_sizes, _ = layout(precombined)
            (pc_packed, _, _), = pc_blocks["BSPackedCombinedSharedGeomDataExtra"]
            pc_shape = pc_blocks["BSMeshLODTriShape"][0]
            pc_index, pc_start, pc_size = pc_shape
            # As written by nifly the shape keeps its vertex data and is drawn.
            pc_out = run(directory / "fo4-precombined.nif")
            assert len(pc_out["meshes"]) == 1 and pc_out["bounds"] == {"min":[8,22,30], "max":[10,24,30]}, pc_out
            assert pc_out["warnings"] == [f"Block {pc_packed} (BSPackedCombinedSharedGeomDataExtra): {reason}"], pc_out
            # With one extra data ref, Data Size sits at byte 118 and the vertex
            # data starts at 122; the three LOD sizes still end the block.
            empty = splice(precombined, pc_sizes, pc_shape, pc_start + 122, pc_start + pc_size - 12, b"")
            struct.pack_into("<I", empty, pc_start + 118, 0)
            pc_out = run(write("mutated.nif", empty))
            assert pc_out["meshes"] == [] and pc_out["bounds"] is None, pc_out
            assert pc_out["warnings"] == [
                f"Block {pc_packed} (BSPackedCombinedSharedGeomDataExtra): {reason}",
                f"Block {pc_index} (BSMeshLODTriShape): {reason}; the shape was skipped"], pc_out
            # A crafted shape can store counts past the limits; the skip comes first.
            large = bytearray(empty)
            struct.pack_into("<I", large, pc_start + 112, 600_000)
            assert run(write("mutated.nif", large)) == pc_out, "precombined triangle count"
            # Without the extra data ref the same empty shape is still an error.
            struct.pack_into("<I", empty, pc_start + 4, 0)
            unlinked = splice(empty, pc_sizes, (pc_index, pc_start, 134), pc_start + 8, pc_start + 12, b"")
            run(write("mutated.nif", unlinked), "BSTriShape declared data size is inconsistent")
        if game in ("fo3", "ob"):
            # 500 strips of 65000 points (about 32 million triangles, just under
            # the 64 MiB input limit) must hit the triangle limit before nifly
            # converts them. Converting them first runs out of memory at 256 MiB.
            strips = (directory / f"{game}-strips.nif").read_bytes()
            strip_blocks, strip_sizes, _ = layout(strips)
            block = strip_blocks["NiTriStripsData"][0]
            # The generated block ends with one strip [0,1,2,3]: strip count,
            # length, has points, points.
            tail = struct.pack("<HHB4H", 1, 4, 1, 0, 1, 2, 3)
            end = block[1] + block[2]
            assert strips[end - len(tail):end] == tail
            large = (struct.pack("<H500H", 500, *[65000] * 500) + b"\x01" +
                     struct.pack("<4H", 0, 1, 2, 3) * (500 * 65000 // 4))
            run(write("mutated.nif", splice(strips, strip_sizes, block, end - len(tail), end, large)),
                "triangle limit", memory=256 * 1024 * 1024)
            # Strips without points give no triangle list.
            no_points = splice(strips, strip_sizes, block, end - len(tail), end, struct.pack("<HHB", 1, 4, 0))
            skipped(write("mutated.nif", no_points), "geometry has no triangle list and was skipped")
        for length in [0, 10, 39, 80, len(original)//2, len(original)-1]:
            run(write("truncated.nif", original[:length]), "NIF")
        run(write("trailing.nif", original + b"\x00"), "trailing")
        corrupt = bytearray(original)
        corrupt[original.index(b"\n") + 5] = 0
        run(write("endian.nif", corrupt), "endian")
    # The version gate reads the raw header before nifly does, so other games
    # get a message naming what was found.
    run(write("morrowind.nif", b"NetImmerse File Format, Version 4.0.0.2\n" + bytes([2, 0, 0, 4])), "4.0.0.2 (Morrowind)")
    sse = (directory / "sse-valid.nif").read_bytes()
    newline = sse.index(b"\n")
    for stream, reason in [(172, "stream 172 (Starfield)"), (155, "stream 155 (Fallout 76)"), (131, "stream 131")]:
        corrupt = bytearray(sse)
        struct.pack_into("<I", corrupt, newline + 14, stream)
        run(write("other-game.nif", corrupt), reason)
    ob = (directory / "ob-valid.nif").read_bytes()
    newline = ob.index(b"\n")
    for at, value, reason in [(newline + 6, 10, "user version 10 for 20.0.0.5"),
                              (newline + 1, 0x0A020000, "version 10.2.0.0")]:
        corrupt = bytearray(ob)
        struct.pack_into("<I", corrupt, at, value)
        run(write("other-game.nif", corrupt), reason)
    # Oblivion 20.0.0.4 is accepted with user version 11 and 10.
    corrupt = bytearray(ob)
    struct.pack_into("<I", corrupt, newline + 1, 0x14000004)
    for user in [11, 10]:
        struct.pack_into("<I", corrupt, newline + 6, user)
        data = run(write("ob-20004.nif", corrupt))
        assert (data["nif_version"], data["user_version"]) == ("20.0.0.4", user), data
        assert len(data["meshes"]) == 1, data
    # Oblivion: nifly cuts inline strings at 2048 bytes, a block type without
    # a parser cannot be skipped, and NiPixelData allocates one vector per
    # face before reading any pixel.
    blocks, _, _ = layout(ob)
    (_, offset, _), = blocks["NiSourceTexture"]
    at = offset + 13  # empty NiObjectNET (12 bytes), then the use-external flag
    length, = struct.unpack_from("<I", ob, at)
    run(write("long-path.nif", ob[:at] + struct.pack("<I", 3000) + b"t" * 3000 + ob[at + 4 + length:]),
        "inline string limit")
    unknown = (directory / "ob-unknown-type.nif").read_bytes()
    run(write("unknown-type.nif", unknown.replace(b"NiIntegerExtraData", b"NiIntegerExtraDatX")),
        "unsupported NIF block type NiIntegerExtraDatX: files before 20.2.0.5 have no block sizes")
    embedded = (directory / "ob-embedded.nif").read_bytes()
    blocks, _, _ = layout(embedded)
    (_, offset, size), = blocks["NiPixelData"]
    corrupt = bytearray(embedded)
    # No pixels are stored, so pixel count and face count end the block.
    assert struct.unpack_from("<I", embedded, offset + size - 8) == (0,)
    struct.pack_into("<II", corrupt, offset + size - 8, 1, 10_000_000)
    run(write("faces.nif", corrupt), "NIF preview")
    # Oblivion files have no block sizes, so the nif.xml block lengths must add
    # up to the file length, and NiSourceTexture must keep its pixel data ref.
    texture = b"textures\\synthetic\\diffuse.dds"
    for mode in ["valid", "embedded", "strips"]:
        original = (directory / f"ob-{mode}.nif").read_bytes()
        blocks, size_table, footer = layout(original)
        assert size_table is None
        roots, = struct.unpack_from("<I", original, footer)
        assert footer + 4 + 4 * roots == len(original), (mode, footer, len(original))
        (_, offset, _), = blocks["NiSourceTexture"]
        if mode != "embedded":
            source = b"\x01" + struct.pack("<I", len(texture)) + texture + struct.pack("<i", -1)
        else:
            (pixel_data, _, _), = blocks["NiPixelData"]
            source = b"\x00" + struct.pack("<I", len(texture)) + texture + struct.pack("<i", pixel_data)
        # Empty name, no extra data and no controller come first.
        assert original[offset:offset + 12] == struct.pack("<IIi", 0, 0, -1), mode
        assert original[offset + 12:].startswith(source), (mode, original[offset + 12:offset + 60])
    large = directory / "too-large.nif"
    with large.open("wb") as stream:
        stream.truncate(64 * 1024 * 1024 + 1)
    run(large, "input limit")
    run(directory, "regular file")
    fifo = directory / "pipe.nif"
    import os
    os.mkfifo(fifo)
    run(fifo, "regular file")
    link = directory / "link.nif"
    link.symlink_to(directory / "le-valid.nif")
    run(link, "regular file")
    gui_fixtures = Path(__file__).resolve().parents[2] / "eidos-gui" / "tests" / "fixtures"
    for game in ["le", "sse", "fo3", "fo4", "ob"]:
        checked_in = Path(__file__).parent / "fixtures" / f"{game}-valid.nif"
        assert checked_in.read_bytes() == (directory / f"{game}-valid.nif").read_bytes()
        # The GUI tests parse this JSON, so it must match what the helper prints.
        gui_json = json.loads((gui_fixtures / f"nif_render_{game}.json").read_bytes())
        assert run(checked_in) == gui_json, game
print(f"{executions} NIF subprocess checks passed: golden geometry, transforms, materials, malformed inputs and limits")
