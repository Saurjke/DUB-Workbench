# Audio Sync — editing differences (experimental)

> Development preview v0.3.75 Update 12. The public release may not yet include these features. The diagrams are illustrative, not measurements of actual files.

## Different intros
Matching continues throughout the recording. If shared content starts at 03:00 in the reference and 02:57 in the dub, the local delay is +3000 ms. The unmatched opening is a review zone, not a proven replacement boundary.

![Different intros](assets/audio-content-intro-en.svg)

## Missing or additional audio
At unchanged speed, a jump from +3000 to +33000 ms means the dub is 30 seconds shorter between shared anchors. A decrease from +33000 to +23000 ms suggests ten seconds of additional content. The difference in durations is not the width of the inspection region.

![Missing content](assets/audio-content-cut-en.svg)

## Local delay over time
Horizontal lines estimate local offsets on matching material. Dashed connectors indicate transitions, not measurements inside unmatched sections. Smooth drift may indicate speed differences; resolve speed first. Equal-duration replacements may leave offset unchanged.

![Local delay](assets/audio-content-delay-en.svg)

## Content map and workflow
![Content map](assets/audio-content-map-en.svg)

- Green: shared acoustic features; red: probable differences; amber: uncertain; gray: silence or missing signal.
- Run the normal delay/FPS analysis first; enable content analysis only when needed.
- Inspect local delays and approximate review ranges, export separate Audacity labels, edit manually, and compare before/after against the same unchanged reference.
- Shared background is not proof of identical speech. A suspected cut is not proof of a missing scene. The experimental map uses approximately two-second windows on a one-second grid, not frame-accurate edit boundaries. No files are automatically edited.
