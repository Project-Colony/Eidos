// Synthetic geometry only; no game files or assets are included.
#include "NifFile.hpp"
#include <filesystem>
#include <limits>
#include <stdexcept>
#include <vector>

using namespace nifly;

int main(int argc, char **argv) {
  if (argc != 2)
    return 1;
  std::filesystem::create_directories(argv[1]);
  struct Game {
    std::string prefix;
    NiVersion version;
    std::vector<std::string> extraModes;
  };
  const std::vector<Game> games{
      {"le",
       NiVersion::getSK(),
       {"effect-vertex-alpha", "effect-no-vertex-alpha", "refraction",
        "refraction-only", "marker-effect-only", "geometry-marker-effect",
        "effect-only", "vertex-alpha"}},
      {"sse",
       NiVersion::getSSE(),
       {"effect-vertex-alpha", "effect-no-vertex-alpha", "effect-no-blend",
        "effect-textured", "effect-no-colors", "refraction", "refraction-only",
        "marker-effect-only", "geometry-marker-effect", "effect-only",
        "vertex-alpha"}},
      {"fo3",
       NiVersion::getFO3(),
       {"strips", "nolighting", "refraction-flag", "stencil-ccw", "segmented",
        "refraction", "refraction-only", "vertex-alpha", "vertex-alpha-no-flag",
        "vertex-alpha-negative"}},
      {"fo4",
       NiVersion::getFO4(),
       {"effect", "full-precision", "meshlod", "effect-bgem-untextured",
        "refraction", "refraction-only", "precombined"}},
      {"ob",
       NiVersion::getOB(),
       {"strips", "embedded", "unknown-type", "stencil-ccw"}}};
  for (const auto &game : games) {
    // Fallout 3 and Oblivion keep every property in propertyRefs: nifly
    // writes the dedicated shader and alpha refs only for stream > 34.
    const bool fo3 = game.prefix == "fo3", fo4 = game.prefix == "fo4",
               ob = game.prefix == "ob";
    std::vector<std::string> modes{"valid",
                                   "mirrored",
                                   "bad-index",
                                   "nan",
                                   "nan-position",
                                   "cycle",
                                   "dangling",
                                   "skinned",
                                   "unsupported",
                                   "no-normals",
                                   "singular",
                                   "singular-rotation",
                                   "tiny-composed-scale",
                                   "huge-scale",
                                   "shear",
                                   "deep",
                                   "many-vertices",
                                   "output-limit",
                                   "bad-alpha",
                                   "alpha-129",
                                   "negative-alpha",
                                   "zero-alpha",
                                   "nan-alpha",
                                   "bad-uvs",
                                   "uv-transform",
                                   "nan-uv-scale",
                                   "duplicate-parent",
                                   "bad-utf8",
                                   "switch",
                                   "switch-out-of-range",
                                   "lod",
                                   "hidden",
                                   "editor-marker",
                                   "editor-marker-only",
                                   "visibility-marker"};
    modes.insert(modes.end(), game.extraModes.begin(), game.extraModes.end());
    for (const auto &mode : modes) {
      // Fallout 3 and Oblivion shaders have no UV transform, and one
      // Oblivion texture path cannot reach the 64 MiB output limit.
      if (((mode == "uv-transform" || mode == "nan-uv-scale") && (fo3 || ob)) ||
          (mode == "output-limit" && ob))
        continue;
      NifFile nif;
      nif.Create(game.version);
      auto &hdr = nif.GetHeader();
      const bool strips = mode == "strips";
      std::vector<Vector3> vertices{{0, 0, 0}, {1, 0, 0}, {0, 1, 0}};
      std::vector<Vector3> normals(3, Vector3(0, 0, 1));
      std::vector<Vector2> uvs{{0, 0}, {1, 0}, {0, 1}};
      std::vector<Triangle> triangles{{0, 1, 2}};
      if (strips) {
        // Strip [0,1,2,3] decodes to these two triangles; nifly writes only
        // their count for NiTriStripsData.
        vertices.push_back({1, 1, 0});
        normals.push_back({0, 0, 1});
        uvs.push_back({1, 1});
        triangles.push_back({1, 3, 2});
      }
      if (mode == "shear")
        normals.assign(normals.size(), Vector3(0.70710678f, 0.70710678f, 0));
      if (mode == "many-vertices") {
        vertices.resize(60000);
        normals.resize(60000, Vector3(0, 0, 1));
        uvs.resize(60000);
      }
      if (mode == "nan-position")
        vertices[0].x = std::numeric_limits<float>::quiet_NaN();
      // Half-float UVs (Skyrim SE, Fallout 4) store 1e30 as infinity. The
      // third pair is bad in V only, as 64 vanilla Fallout 4 vertices are.
      if (mode == "bad-uvs")
        uvs = {{std::numeric_limits<float>::quiet_NaN(), 0.5f},
               {1e30f, 0},
               {0.25f, std::numeric_limits<float>::quiet_NaN()}};
      // Generated normals sum to 3.6e9 here, past the 1e9 limit, while the
      // positions fit a half float.
      if (mode == "no-normals")
        for (auto &v : vertices)
          v *= 60000.0f;
      const auto normalsPtr = mode == "no-normals" ? nullptr : &normals;
      // CreateShapeFromData would write a Fallout 3 shader into an Oblivion
      // file and cannot make strips, so those games build geometry by hand.
      auto makeShape = [&](const std::string &name) -> NiShape * {
        if (!fo3 && !ob) {
          auto created = nif.CreateShapeFromData(name, &vertices, &triangles,
                                                 &uvs, normalsPtr);
          if (mode != "meshlod" && mode != "precombined")
            return created;
          auto lod = std::make_unique<BSMeshLODTriShape>();
          lod->Create(hdr.GetVersion(), &vertices, &triangles, &uvs,
                      normalsPtr);
          // The BSTriShape constructor marks the vertex format as skinned.
          lod->SetSkinned(false);
          lod->name.get() = name;
          lod->lodSize0 = 1;
          lod->ShaderPropertyRef()->index = created->ShaderPropertyRef()->index;
          auto result = lod.get();
          hdr.ReplaceBlock(nif.GetBlockID(created), std::move(lod));
          return result;
        }
        std::unique_ptr<NiTriBasedGeomData> data;
        std::unique_ptr<NiTriBasedGeom> geometry;
        if (strips) {
          auto stripsData = std::make_unique<NiTriStripsData>();
          // NiTriStripsData::SetTriangles is a no-op, so fill the strip.
          stripsData->stripsInfo.stripLengths.resize(1);
          stripsData->stripsInfo.stripLengths[0] = 4;
          stripsData->stripsInfo.points = {{0, 1, 2, 3}};
          data = std::move(stripsData);
          geometry = std::make_unique<NiTriStrips>();
        } else {
          data = std::make_unique<NiTriShapeData>();
          if (mode == "segmented") {
            // One segment covers the golden triangle.
            auto segmented = std::make_unique<BSSegmentedTriShape>();
            BSGeometrySegmentData segment;
            segment.numTris = 1;
            segmented->SetSegments({segment});
            geometry = std::move(segmented);
          } else {
            geometry = std::make_unique<NiTriShape>();
          }
        }
        data->Create(hdr.GetVersion(), &vertices, &triangles, &uvs, normalsPtr);
        geometry->name.get() = name;
        geometry->SetGeomData(data.get());
        geometry->DataRef()->index = hdr.AddBlock(std::move(data));
        auto result = geometry.get();
        nif.GetRootNode()->childRefs.AddBlockRef(
            hdr.AddBlock(std::move(geometry)));
        return result;
      };
      auto shape = makeShape("Synthetic \"triangle\"");
      auto addProperty = [&](auto block) {
        auto result = block.get();
        shape->propertyRefs.AddBlockRef(hdr.AddBlock(std::move(block)));
        return result;
      };
      NiShader *shader = nullptr;
      // An untextured Fallout 3 shadow card that fades by vertex alpha.
      const bool vertexAlpha = mode == "vertex-alpha" ||
                               mode == "vertex-alpha-no-flag" ||
                               mode == "vertex-alpha-negative";
      if (fo3 && (mode == "nolighting" || vertexAlpha)) {
        auto noLighting = std::make_unique<BSShaderNoLightingProperty>();
        if (vertexAlpha)
          noLighting->SetVertexAlpha(mode != "vertex-alpha-no-flag");
        else
          noLighting->baseTexture.get() = "textures\\synthetic\\diffuse.dds";
        shader = addProperty(std::move(noLighting));
      } else if (fo3) {
        auto lighting = std::make_unique<BSShaderPPLightingProperty>();
        lighting->TextureSetRef()->index = hdr.AddBlock(
            std::make_unique<BSShaderTextureSet>(hdr.GetVersion()));
        // SetDoubleSided sets this bit, which means refraction tint on
        // Fallout 3; the mesh stays one-sided.
        if (mode == "refraction-flag")
          lighting->shaderFlags2 |= F3SF2_REFRACTION_TINT;
        shader = addProperty(std::move(lighting));
      } else if (ob) {
        auto source = std::make_unique<NiSourceTexture>();
        source->fileName.get() = "textures\\synthetic\\diffuse.dds";
        if (mode == "embedded") {
          source->useExternal = false;
          source->dataRef.index = hdr.AddBlock(std::make_unique<NiPixelData>());
        }
        auto texturing = std::make_unique<NiTexturingProperty>();
        texturing->hasBaseTex = true;
        texturing->baseTex.sourceRef.index = hdr.AddBlock(std::move(source));
        addProperty(std::move(texturing));
      } else {
        shader = nif.GetShader(shape);
      }
      BSShaderTextureSet *textureSet = nullptr;
      if (shader && shader->HasTextureSet()) {
        textureSet = hdr.GetBlock(shader->TextureSetRef());
        textureSet->textures[0].get() = "textures\\synthetic\\diffuse.dds";
        textureSet->textures[1].get() = "textures\\synthetic\\normal.dds";
      }
      NiShader *alphaSource = shader;
      auto alpha = std::make_unique<NiAlphaProperty>();
      alpha->flags = 4845;
      alpha->threshold = 42;
      if (fo3 || ob) {
        auto material = std::make_unique<NiMaterialProperty>();
        material->SetAlpha(0.5f);
        alphaSource = addProperty(std::move(material));
        addProperty(std::move(alpha));
        if (mode != "refraction-flag") {
          // nifly writes flags bits 10-11 for Fallout 3 and drawMode for
          // Oblivion; both are set so one stencil serves both games.
          auto stencil = std::make_unique<NiStencilProperty>();
          const uint32_t draw = mode == "stencil-ccw" ? DRAW_CCW : DRAW_BOTH;
          stencil->flags = static_cast<uint16_t>((stencil->flags & ~DRAW_MASK) |
                                                 (draw << DRAW_POS));
          stencil->drawMode = draw;
          addProperty(std::move(stencil));
        }
      } else {
        shader->SetAlpha(0.5f);
        shader->SetDoubleSided(true);
        if (fo4) {
          shader->name.get() = "materials\\synthetic\\triangle.bgsm";
          shader->SetWetMaterialName("");
        }
        shape->AlphaPropertyRef()->index = hdr.AddBlock(std::move(alpha));
      }
      auto root = nif.GetRootNode();
      root->transform.translation = Vector3(10, 20, 30);
      root->transform.rotation = Matrix3(0, -1, 0, 1, 0, 0, 0, 0, 1);
      root->transform.scale = 2;
      auto child = std::make_unique<NiNode>();
      auto childPtr = child.get();
      child->name.get() = "Parent";
      child->transform.translation = Vector3(1, 0, 0);
      auto childId = hdr.AddBlock(std::move(child));
      root->childRefs.AddBlockRef(childId);
      NiNode *parent = childPtr;
      const bool lod = mode == "lod";
      // A switch node holds a second shape that must stay hidden, as child 0
      // before the golden triangle. Index 7 names no child at all. NiLODNode
      // shows child 0, so its golden triangle comes first and index 1 is
      // ignored.
      auto addInactive = [&](NiNode *node) {
        auto inactive = std::make_unique<NiNode>();
        auto inactivePtr = inactive.get();
        inactive->name.get() = "Inactive";
        node->childRefs.AddBlockRef(hdr.AddBlock(std::move(inactive)));
        nif.SetParentNode(makeShape("Inactive \"triangle\""), inactivePtr);
      };
      if (mode == "switch" || mode == "switch-out-of-range" || lod) {
        std::unique_ptr<NiSwitchNode> switchNode;
        if (lod)
          switchNode = std::make_unique<NiLODNode>();
        else
          switchNode = std::make_unique<NiSwitchNode>();
        switchNode->name.get() = "Switch";
        switchNode->index = mode == "switch-out-of-range" ? 7 : 1;
        parent = switchNode.get();
        childPtr->childRefs.AddBlockRef(hdr.AddBlock(std::move(switchNode)));
        if (!lod)
          addInactive(parent);
      }
      nif.SetParentNode(shape, parent);
      if (lod)
        addInactive(parent);
      // Display skips (markers, effect cards, refraction) are turned off when
      // nothing else would be shown; hidden objects must stay hidden then.
      const bool markerEffectOnly = mode == "marker-effect-only";
      if (mode == "hidden" || markerEffectOnly) {
        // The hidden shape's scale 0 must not be reached, and the shape under
        // the hidden node is reported as outside the displayed scene.
        auto ordered = std::make_unique<BSOrderedNode>();
        auto orderedPtr = ordered.get();
        childPtr->childRefs.AddBlockRef(hdr.AddBlock(std::move(ordered)));
        auto hidden = makeShape("Hidden");
        hidden->flags |= 1;
        hidden->transform.scale = 0;
        hidden->transform.translation = Vector3(1000, 0, 0);
        nif.SetParentNode(hidden, orderedPtr);
        auto hiddenNode = std::make_unique<NiNode>();
        auto hiddenNodePtr = hiddenNode.get();
        hiddenNode->flags |= 1;
        childPtr->childRefs.AddBlockRef(hdr.AddBlock(std::move(hiddenNode)));
        nif.SetParentNode(makeShape("Under hidden node"), hiddenNodePtr);
      }
      // Fallout 4 names its plant visibility boxes VisibilityEditorMarker:0.
      if (mode == "editor-marker" || mode == "geometry-marker-effect" ||
          mode == "visibility-marker") {
        auto marker =
            makeShape(mode == "visibility-marker" ? "VisibilityEditorMarker:0"
                                                  : "EditorMarker:0");
        marker->transform.translation = Vector3(1000, 0, 0);
        nif.SetParentNode(marker, childPtr);
      }
      // A far untextured effect card that fades by vertex alpha, as Skyrim
      // projectile trails. Each control drops one condition: no Vertex_Alpha
      // flag, no blending, no vertex colors, a source texture, or a Fallout 4
      // material name.
      if (mode == "effect-vertex-alpha" || mode == "effect-no-vertex-alpha" ||
          mode == "effect-no-blend" || mode == "effect-bgem-untextured" ||
          mode == "effect-textured" || mode == "effect-no-colors" ||
          markerEffectOnly || mode == "geometry-marker-effect" ||
          mode == "effect-only") {
        auto card = makeShape("Effect card");
        card->transform.translation = Vector3(1000, 0, 0);
        nif.SetParentNode(card, childPtr);
        auto effect = std::make_unique<BSEffectShaderProperty>();
        if (fo4)
          effect->name.get() = "materials\\synthetic\\trail.bgem";
        if (mode == "effect-textured")
          effect->sourceTexture.get() = "textures\\synthetic\\glow.dds";
        effect->SetVertexAlpha(mode != "effect-no-vertex-alpha");
        card->ShaderPropertyRef()->index = hdr.AddBlock(std::move(effect));
        if (mode != "effect-no-colors")
          nif.SetColorsForShape(
              card,
              std::vector<Color4>(vertices.size(), Color4(1, 1, 1, 0.1f)));
        auto blend = std::make_unique<NiAlphaProperty>();
        blend->flags = mode == "effect-no-blend" ? 0x10EC : 0x10ED;
        card->AlphaPropertyRef()->index = hdr.AddBlock(std::move(blend));
      }
      // Far cards with the Refraction flag, one per Fallout 3 shader class.
      // The Fallout 4 card names no material file, so it is skipped too.
      if (mode == "refraction") {
        std::vector<std::unique_ptr<BSShaderProperty>> fo3Shaders;
        fo3Shaders.push_back(std::make_unique<BSShaderPPLightingProperty>());
        fo3Shaders.push_back(std::make_unique<Lighting30ShaderProperty>());
        for (size_t i = 0; i < (fo3 ? 2 : 1); ++i) {
          auto card = makeShape(i ? "Warp 30" : "Warp");
          card->transform.translation = Vector3(1000, 0, 0);
          nif.SetParentNode(card, childPtr);
          if (fo3) {
            fo3Shaders[i]->shaderFlags1 |= F3SF1_REFRACTION;
            card->propertyRefs.AddBlockRef(
                hdr.AddBlock(std::move(fo3Shaders[i])));
          } else {
            dynamic_cast<BSShaderProperty *>(nif.GetShader(card))
                ->shaderFlags1 |= SLSF1_REFRACTION;
          }
        }
      }
      // Lowercase: the name rule ignores ASCII case.
      if (mode == "editor-marker-only" || markerEffectOnly)
        shape->name.get() = "editormarker";
      // The golden shape is hidden, so the effect card is the only drawable
      // shape and no marker starts the second walk.
      if (mode == "effect-only")
        shape->flags |= 1;
      // The golden shape, the only shape of the file, gets the Refraction flag.
      // In Fallout 4 it names a BGSM file, which decides instead of the flag.
      if (mode == "refraction-only") {
        auto flagged = dynamic_cast<BSShaderProperty *>(shader);
        if (fo3)
          flagged->shaderFlags1 |= F3SF1_REFRACTION;
        else
          flagged->shaderFlags1 |= SLSF1_REFRACTION;
      }
      // NaN and 2 must come out as 1, -1 and -inf as 0. Skyrim gets the same
      // flag and colors and must output no alphas; LE stores them in
      // NiTriShapeData too.
      if (vertexAlpha) {
        if (!fo3)
          dynamic_cast<BSShaderProperty *>(shader)->SetVertexAlpha(true);
        if (mode == "vertex-alpha-negative")
          nif.SetColorsForShape(
              shape,
              {Color4(0, 0, 0, -1), Color4(0, 0, 0, 0.5f),
               Color4(0, 0, 0, -std::numeric_limits<float>::infinity())});
        else
          nif.SetColorsForShape(
              shape, {Color4(0, 0, 0, 0.25f),
                      Color4(0, 0, 0, std::numeric_limits<float>::quiet_NaN()),
                      Color4(0, 0, 0, 2)});
      }
      if (mode == "mirrored")
        shape->transform.scale = -1;
      if (mode == "singular")
        shape->transform.scale = 0;
      if (mode == "singular-rotation")
        shape->transform.rotation = Matrix3(1, 0, 0, 0, 1, 0, 0, 0, 0);
      // Each local scale is usable; the composed one (2e-14) is not.
      if (mode == "tiny-composed-scale") {
        childPtr->transform.scale = 1e-7f;
        shape->transform.scale = 1e-7f;
      }
      // Above the 1e9 limit, and infinite once the root scale 2 is applied.
      if (mode == "huge-scale")
        shape->transform.scale = 3e38f;
      if (mode == "shear") {
        root->transform.Clear();
        childPtr->transform.Clear();
        shape->transform.rotation = Matrix3(2, 0, 0, 0, 1, 0, 0, 0, 1);
      }
      if (mode == "bad-index") {
        triangles[0].p3 = 9;
        shape->SetTriangles(triangles);
      }
      // On the parent node, so the shape below it is skipped too.
      if (mode == "nan")
        childPtr->transform.translation.x =
            std::numeric_limits<float>::quiet_NaN();
      if (mode == "cycle")
        childPtr->childRefs.AddBlockRef(nif.GetBlockID(root));
      if (mode == "dangling")
        childPtr->childRefs.AddBlockRef(99999);
      if (mode == "skinned") {
        // NiShape::SetSkinned does nothing for NiTriShape (only BSTriShape
        // overrides it). LE keeps its old bytes and relies on the shader flag;
        // Fallout 3 and Oblivion get a skin instance.
        if (fo3 || ob)
          shape->SkinInstanceRef()->index =
              hdr.AddBlock(std::make_unique<NiSkinInstance>());
        else
          shape->SetSkinned(true);
        if (shader)
          shader->SetSkinned(true);
      }
      if (mode == "unsupported" || mode == "unknown-type")
        hdr.AddBlock(std::make_unique<NiIntegerExtraData>());
      if (mode == "bad-utf8")
        shape->name.get() = std::string("\xc0\x80", 2);
      if (mode == "bad-alpha")
        alphaSource->SetAlpha(2);
      if (mode == "alpha-129")
        alphaSource->SetAlpha(129);
      if (mode == "negative-alpha")
        alphaSource->SetAlpha(-0.00332409982f);
      if (mode == "zero-alpha")
        alphaSource->SetAlpha(0);
      if (mode == "nan-alpha")
        alphaSource->SetAlpha(std::numeric_limits<float>::quiet_NaN());
      if (mode == "duplicate-parent")
        root->childRefs.AddBlockRef(nif.GetBlockID(shape));
      if (mode == "uv-transform") {
        auto lighting = dynamic_cast<BSLightingShaderProperty *>(shader);
        lighting->uvScale = Vector2(2, 3);
        lighting->uvOffset = Vector2(0.25f, 0.5f);
      }
      if (mode == "nan-uv-scale")
        dynamic_cast<BSLightingShaderProperty *>(shader)->uvScale =
            Vector2(std::numeric_limits<float>::quiet_NaN(), 1);
      if (mode == "output-limit") {
        textureSet->textures.resize(16);
        for (auto &path : textureSet->textures)
          path.get() = std::string(4096, '\x01');
        for (int i = 0; i < 180; ++i) {
          auto duplicate = makeShape("Repeated material");
          if (fo3)
            duplicate->propertyRefs.AddBlockRef(nif.GetBlockID(shader));
          else
            duplicate->ShaderPropertyRef()->index = nif.GetBlockID(shader);
        }
      }
      if (mode == "deep") {
        auto last = childPtr;
        for (int i = 0; i < 260; ++i) {
          auto node = std::make_unique<NiNode>();
          auto ptr = node.get();
          last->childRefs.AddBlockRef(hdr.AddBlock(std::move(node)));
          last = ptr;
        }
        nif.SetParentNode(shape, last);
      }
      if (mode == "many-vertices") {
        for (int i = 0; i < 4; ++i)
          makeShape("Large");
      }
      if (mode == "effect") {
        auto effect = std::make_unique<BSEffectShaderProperty>();
        effect->name.get() = "materials\\synthetic\\glow.bgem";
        effect->sourceTexture.get() = "textures\\synthetic\\glow.dds";
        shape->ShaderPropertyRef()->index = hdr.AddBlock(std::move(effect));
      }
      if (mode == "full-precision")
        dynamic_cast<BSTriShape *>(shape)->SetFullPrecision(true);
      if (mode == "precombined") {
        // A precombined shape points at its geometry in Geometry.csg through
        // this block. nifly writes the vertex data anyway; test_preview.py
        // removes it and stores Data Size 0, as the game files do.
        auto packed = std::make_unique<BSPackedCombinedSharedGeomDataExtra>();
        packed->name.get() = "PCD";
        shape->extraDataRefs.AddBlockRef(hdr.AddBlock(std::move(packed)));
      }
      // Oblivion keeps tangents in an extra NiBinaryExtraData block that the
      // preview does not read; without tangents nifly writes no such block.
      if (ob)
        for (auto geometry : nif.GetShapes())
          geometry->SetTangents(false);
      NifSaveOptions options;
      options.optimize = false;
      options.sortBlocks = false;
      auto path =
          std::filesystem::path(argv[1]) / (game.prefix + "-" + mode + ".nif");
      if (nif.Save(path, options) != 0)
        throw std::runtime_error("fixture save failed");
    }
  }
}
