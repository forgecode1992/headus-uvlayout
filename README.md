<h1 align="center">Headus Uvlayout - UV Unwrapping and Mesh Flattening Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Headus Uvlayout - UV unwrapping, mesh flattening, texture mapping, 3D UV editor</i></p>

<p align="center"><img src="./assets/cover.png" alt="Headus Uvlayout on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🖱️ Open the Setup Guide</h2>

<p align="center">
  <a href="https://forgecode1992.github.io/headus-uvlayout/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Headus Uvlayout

Headus Uvlayout is a UV unwrapping and mesh flattening application from Headus, used by 3D artists to cut, relax, and pack UV maps for game and film assets. It works on imported polygon meshes and exports UV layouts back to common 3D formats.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 16 GB |
| GPU | OpenGL 2.1 capable | Dedicated GPU with OpenGL 3.3 |
| Storage | 200 MB free | 1 GB free SSD space |
| Mesh input | OBJ, DXF, PLY | OBJ with quad-dominant topology |

## Recipes

### Recipe 1: Import a mesh and start a new UV session

Load an existing model so you can begin cutting seams and flattening shells.

1. Open the Load panel and choose your OBJ or PLY file from disk.
2. Set the import scale and axis orientation in the dialog, then confirm.
3. Switch to the UV view and press the Symmetry button if the model is mirrored.
4. Save the session with File > Save so your UV state persists.

**Gotcha:** Meshes with n-gons or duplicate vertices may load with split shells, so weld points first in your modeling package.

### Recipe 2: Cut seams along a character's limbs

Define where the UV island breaks before flattening so the limbs unwrap cleanly.

1. Enter Edge mode and drag-select a loop of edges down the inner arm.
2. Press C to cut the selected edges into a seam.
3. Repeat for the torso-to-leg boundary, then press Enter to confirm.
4. Press F to flatten the resulting shell and check for overlap.

**Gotcha:** Cutting across a dense triangulated area can create tiny slivers, so cut along existing edge loops whenever possible.

### Recipe 3: Relax a distorted UV shell

Smooth stretched or pinched UVs after a rough flatten so texel density evens out.

1. Select the shell with the Move tool and press R to enter Relax mode.
2. Drag the mouse over the distorted region to apply local relaxation.
3. Hold Shift and drag to pin down areas you want to stay fixed.
4. Press F again to re-flatten once the relaxation looks stable.

**Gotcha:** Over-relaxing collapses borders inward, so re-check the shell perimeter against the 3D view.

### Recipe 4: Pack UV islands into the 0-1 tile
​
Arrange all shells efficiently before export so texture space is fully used.

1. Select all shells with Ctrl+A in the UV view.
2. Open the Pack panel and set padding to your target (start with 4 pixels).
3. Enable rotation and click Pack to arrange the islands.
4. Adjust scale in the Pack panel if the layout needs more breathing room.

**Gotcha:** The packer ignores shells marked as hidden, so unhide any islands before packing or they will be dropped from the layout.

### Recipe 5: Export a UV map back to OBJ

Save the unwrapped mesh so your DCC package or engine can use the new UVs.

1. Open File > Save and choose OBJ as the export format.
2. Check the box to include UV coordinates and normals.
3. Set the target directory and confirm the export.
4. Reimport into your 3D application and verify the UV channel.

**Gotcha:** Exporting to an already open file in another program can silently overwrite unsaved work, so close or rename the target first.

### Recipe 6: Match texel density across multiple shells

Even out texture resolution between large and small UV islands.

1. Select the shells you want to compare in the UV view.
2. Open the Texel Density panel and read the current value per shell.
3. Type a target density value and click Apply to scale the shells.
4. Re-pack the layout after adjusting density to fit everything in the tile.

**Gotcha:** Scaling density on one shell can push neighbors off the 0-1 tile, so always pack after a density change.

## FAQ

### Does Headus Uvlayout support symmetry for mirrored meshes?
​
Yes. Enable the Symmetry mode in the UV view and the tool mirrors cuts and flatten operations across the model's center plane, which saves time on characters and vehicles.

### Can I import a mesh from Blender or Maya?

Both packages can export OBJ, which Headus Uvlayout reads directly. Export with UVs and normals, then load the OBJ through the Load panel.

### What file formats does the UV export support?

UV layouts can be saved back to OBJ, and the program also writes supported formats for round-tripping with modeling and game engine workflows.

### How do I fix overlapping UVs after flattening?

Use the Overlap check in the UV view to highlight clashing faces, then relax or cut the offending shell and pack again before exporting.

## Notes

Headus Uvlayout is a product of Headus, and all trademarks belong to their respective owners. Feature names, panel labels, and file format support reflect the Windows build and may change between releases.

<!-- m:cfe5f16528 -->

