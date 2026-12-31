# MilkDrop presets

`presets.bin` holds the MilkDrop presets built into the app (`src/ui/milkdrop.rs`), from
projectM's [Cream of the Crop](https://github.com/projectM-visualizer/presets-cream-of-the-crop)
pack: those that need no picture files, sorted by path, packed and compressed with xz by
`make_pack.py`, which says how to build it again and how the file is laid out. A preset that
misbehaves can go in `skip.txt` (one path a line, without `.milk`) before the next build.

The pack's own words on the presets' license (its `LICENSE.md`):

> Milkdrop presets were, in almost all cases, not released under any specific license.
> Theoretically, each preset author holds the full copyright on any released presets. Since
> the presets were freely released and have been used in so many packages and applications
> in the past two decades, it is safe to assume them to be in the public domain.
>
> If any preset author doesn't want their own creation in this repository, please contact
> the projectM team and we will remove the preset(s) from future releases.
