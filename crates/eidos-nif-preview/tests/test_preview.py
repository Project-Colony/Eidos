"""Golden world-space geometry and malformed-input acceptance checks."""
import json
import math
from pathlib import Path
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
    block types in ob-valid.nif and ob-embedded.nif are known.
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
    if kind == "NiTriShapeData":
        _, vertices, _, _, has_vertices = take("iHBBB")  # group ID, keep, compress
        skip(vertices if has_vertices else 0, "3f")
        flags, has_normals = take("HB")
        # Normals, plus tangents and bitangents when flag 4096 is set.
        skip(vertices * (3 if flags & 4096 else 1) if has_normals else 0, "3f")
        if take("4fB")[4]:  # bound, has vertex colors
            skip(vertices, "4f")
        skip(vertices * (flags & 63), "2f")  # UV sets
        # Consistency, additional data, triangle and point counts.
        _, _, triangles, _, has_triangles = take("HiHIB")
        skip(triangles if has_triangles else 0, "3H")
        for _ in range(take("H")[0]):  # match groups
            skip(take("H")[0], "H")
        return pos - start
    counted("B")  # NiObjectNET: name, extra data list, controller
    counted("i")
    take("i")
    if kind in ("NiNode", "NiTriShape"):
        take("H13f")  # NiAVObject: flags, translation, rotation, scale
        counted("i")  # properties
        take("i")  # collision object
    if kind == "NiNode":
        counted("i")  # children
        counted("i")  # effects
    elif kind == "NiTriShape":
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
    for _ in range(3):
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

def run(path, error=None):
    global executions
    executions += 1
    result = subprocess.run([helper, str(path)], capture_output=True, timeout=15)
    if error is not None:
        assert result.returncode != 0, (path, result.stdout[:200])
        assert not result.stdout, (path, "partial JSON on failure")
        assert error in result.stderr.decode(), (path, result.stderr)
        return
    assert result.returncode == 0, (path, result.stderr)
    assert len(result.stdout) <= 64 * 1024 * 1024
    return json.loads(result.stdout)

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
    for game, stream, block_type in [("le", 83, "NiTriShape"), ("sse", 100, "BSTriShape")]:
        data = run(directory / f"{game}-valid.nif")
        assert data["version"] == 1 and data["stream_version"] == stream
        assert data["nif_version"] == "20.2.0.7" and data["user_version"] == 12
        assert not data["warnings"], data["warnings"]
        mesh, = data["meshes"]
        assert mesh["block_type"] == block_type and mesh["name"] == 'Synthetic "triangle"'
        near(mesh["positions"], [[10,22,30], [10,24,30], [8,22,30]])
        near(mesh["normals"], [[0,0,1]] * 3)
        near(mesh["uvs"], [[0,0], [1,0], [0,1]])
        assert mesh["triangles"] == [[0,1,2]]
        assert data["bounds"] == {"min":[8,22,30], "max":[10,24,30]}
        material = mesh["material"]
        assert material["textures"][:2] == ["textures\\synthetic\\diffuse.dds", "textures\\synthetic\\normal.dds"]
        assert material["double_sided"] and material["alpha"] == 0.5
        assert material["alpha_flags"] == 4845 and material["alpha_threshold"] == 42
        mirrored = run(directory / f"{game}-mirrored.nif")["meshes"][0]
        near(mirrored["positions"], [[10,22,30], [10,20,30], [12,22,30]])
        near(mirrored["normals"], [[0,0,-1]] * 3)
        assert mirrored["triangles"] == [[0,2,1]]
        shear = run(directory / f"{game}-shear.nif")["meshes"][0]
        near(shear["normals"], [[1/math.sqrt(5),2/math.sqrt(5),0]] * 3)
        uv_transform = run(directory / f"{game}-uv-transform.nif")["meshes"][0]
        near(uv_transform["uvs"], [[0.25,0.5], [2.25,0.5], [0.25,3.5]])
        no_normals = run(directory / f"{game}-no-normals.nif")
        near(no_normals["meshes"][0]["normals"], [[0,0,1]] * 3)
        assert any("normals" in w for w in no_normals["warnings"])
        unsupported = run(directory / f"{game}-unsupported.nif")
        assert len(unsupported["meshes"]) == 1
        assert any("NiIntegerExtraData" in w for w in unsupported["warnings"])
        skinned = run(directory / f"{game}-skinned.nif")
        assert not skinned["meshes"] and skinned["bounds"] is None
        assert any("skinned" in w for w in skinned["warnings"])
        for mode, reason in [("bad-index","triangle"), ("nan","finite"), ("singular","singular"),
                             ("cycle","cycle"), ("dangling","reference"), ("deep","depth"),
                             ("many-vertices","vertex limit"), ("bad-alpha","alpha"),
                             ("duplicate-parent","multiple parents"), ("bad-utf8","UTF-8"),
                             ("output-limit","JSON output limit")]:
            run(directory / f"{game}-{mode}.nif", reason)
        original = (directory / f"{game}-valid.nif").read_bytes()
        blocks, size_table, footer = layout(original)
        shape_index, shape_offset, shape_size = blocks[block_type][0]
        mutations = [(shape_offset, 999999, "string reference"), (footer + 4, 999999, "reference"),
                     (size_table + shape_index * 4, shape_size + 1, "block size")]
        if game == "sse":
            stored_size, = struct.unpack_from("<I", original, shape_offset + 112)
            mutations += [(shape_offset + 112, stored_size + 1, "data size")]
            descriptor_low, = struct.unpack_from("<I", original, shape_offset + 100)
            mutations += [(shape_offset + 100, descriptor_low ^ 1, "vertex description")]
        for offset, value, reason in mutations:
            corrupt = bytearray(original)
            struct.pack_into("<I", corrupt, offset, value)
            path = directory / "mutated.nif"
            path.write_bytes(corrupt)
            run(path, reason)
        for length in [0, 10, 39, 80, len(original)//2, len(original)-1]:
            path = directory / "truncated.nif"
            path.write_bytes(original[:length])
            run(path, "NIF")
        path = directory / "trailing.nif"
        path.write_bytes(original + b"\x00")
        run(path, "trailing")
        path = directory / "endian.nif"
        corrupt = bytearray(original)
        corrupt[original.index(b"\n") + 5] = 0
        path.write_bytes(corrupt)
        run(path, "endian")
    # Oblivion files have no block sizes, so the nif.xml block lengths must add
    # up to the file length, and NiSourceTexture must keep its pixel data ref.
    texture = b"textures\\synthetic\\diffuse.dds"
    for mode in ["valid", "embedded"]:
        original = (directory / f"ob-{mode}.nif").read_bytes()
        blocks, size_table, footer = layout(original)
        assert size_table is None
        roots, = struct.unpack_from("<I", original, footer)
        assert footer + 4 + 4 * roots == len(original), (mode, footer, len(original))
        (_, offset, _), = blocks["NiSourceTexture"]
        if mode == "valid":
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
    for game in ["le", "sse"]:
        checked_in = Path(__file__).parent / "fixtures" / f"{game}-valid.nif"
        assert checked_in.read_bytes() == (directory / f"{game}-valid.nif").read_bytes()
        run(checked_in)
print(f"{executions} NIF subprocess checks passed: golden geometry, transforms, materials, malformed inputs and limits")
