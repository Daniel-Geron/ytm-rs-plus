# MilkDrop presets

`presets.bin` holds the MilkDrop presets built into the app (`src/ui/milkdrop.rs`), from
projectM's [Cream of the Crop](https://github.com/projectM-visualizer/presets-cream-of-the-crop)
pack: those that need no picture files, sorted by path, packed and compressed with xz by
`make_pack.py`, which says how to build it again and how the file is laid out. A preset that
misbehaves can go in `skip.txt` (one path a line, exactly, without `.milk`) before the next build;
`make_pack.py --from-pack` takes it out of the pack there is, without the original pack.

`skip.txt` leaves out the presets that flash, found by playing each one to made-up dance music
and measuring its brightness frame by frame (the app's `YTM_MILK_SCAN` dev hook, in
`src/ui/milkdrop.rs`). The first scan, 3 s of each, left out 872 of the pack's 7,923 presets
(11%) that cross WCAG's general flash threshold (more than three flashes in a second over the
whole frame: swings of 10% of relative luminance or more each way), swing 25% or more twice a
second or more often, or strobe over half of the frame, 7 times a second or more.

Many of the rest still flashed with the beat, too slowly for those lines, so a stricter scan
followed: 10 s of each, with a quiet bar and a louder drop in the music, the frame measured
whole, in a 4×4 grid and pixel by pixel, in CIE lightness (L*, 0 to 100). It leaves out a preset
when a fifth of the frame or more gets 20 lighter or darker within two frames 3 times or more
(a tenth of it, 12 times), the whole frame gets 10 lighter within three frames once a second,
its lightness swings 10 back and forth 8 times within a second, its color jumps within a frame
once a second, or it pulses (the whole frame 25 lighter within a fifth of a second, 5 times; a
quarter of it 30 lighter, 15 times). A preset plays a little differently each time, so those
near the lines were played up to three more times: one that flashed in any run is out, and so
is one that came near the lines in every run and flashed twice in one of them. That left out
1,466 more (21% of the 7,051), from 44 of Particles' 283 to 321 of Waveform's 966; 5,585 are
left. None crashed projectM.

The pack's own words on the presets' license (its `LICENSE.md`):

> Milkdrop presets were, in almost all cases, not released under any specific license.
> Theoretically, each preset author holds the full copyright on any released presets. Since
> the presets were freely released and have been used in so many packages and applications
> in the past two decades, it is safe to assume them to be in the public domain.
>
> If any preset author doesn't want their own creation in this repository, please contact
> the projectM team and we will remove the preset(s) from future releases.
