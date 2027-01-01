# MilkDrop presets

`presets.bin` holds the MilkDrop presets built into the app (`src/ui/milkdrop.rs`), from
projectM's [Cream of the Crop](https://github.com/projectM-visualizer/presets-cream-of-the-crop)
pack: those that need no picture files, sorted by path, packed and compressed with xz by
`make_pack.py`, which says how to build it again and how the file is laid out. A preset that
misbehaves can go in `skip.txt` (one path a line, exactly, without `.milk`) before the next build;
`make_pack.py --from-pack` takes it out of the pack there is, without the original pack.

`skip.txt` leaves out the presets that flash the whole screen, found by playing each one to
made-up dance music and measuring its brightness frame by frame (the app's `YTM_MILK_SCAN`
dev hook, in `src/ui/milkdrop.rs`): more than three flashes in a second over the whole frame
(WCAG's general flash threshold: swings of 10% of relative luminance or more each way),
swings of 25% or more twice a second or more often, or half of it strobing, 7 times a second
or more. That left out 872 of the pack's 7,923 presets (11%), from 12 of Hypnotic's 231 to 229
of Drawing's 908. None crashed projectM.

The pack's own words on the presets' license (its `LICENSE.md`):

> Milkdrop presets were, in almost all cases, not released under any specific license.
> Theoretically, each preset author holds the full copyright on any released presets. Since
> the presets were freely released and have been used in so many packages and applications
> in the past two decades, it is safe to assume them to be in the public domain.
>
> If any preset author doesn't want their own creation in this repository, please contact
> the projectM team and we will remove the preset(s) from future releases.
