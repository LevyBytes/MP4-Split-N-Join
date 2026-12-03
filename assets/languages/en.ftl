### MP4 Split N Join in English: every message the window shows. A pack for another language,
### assets/languages/<tag>.ftl (de.ftl, pt-BR.ftl), gives the messages it translates; a message
### it leaves out, or gets wrong, shows in English. Names in { $braces } are filled in by the
### program; numbers in them choose plural forms.

# The language's own name for itself, as the Language menu lists it
language-name = English

## Lists

# Three or more things: { $rest } is the others, with commas
list-and = { $rest } and { $last }
# Between a list's items before the last ({ $rest } above); the quotes keep the space
list-comma = { ", " }
# Between the facts of a format: "H.264, 1280 × 720, 60 fps, AAC 48 kHz stereo"
format-comma = { ", " }
# A sentence ending in something the program fills in, then the next: a warning, then what to do
full-stop = { $text }. { $next }
# A sentence that already ends, then the next
next-sentence = { $text } { $next }

## Keys, as the keyboard names them

key-space = Space
key-left-right = Left, Right
key-shift-left = Shift+Left
key-shift-right = Shift+Right
key-shift-left-right = Shift+Left, Shift+Right
key-up-down = Up, Down
key-alt-left-right = Alt+Left, Alt+Right
key-delete = Delete
key-del = Del
key-ctrl-tab = Ctrl+Tab, Ctrl+Shift+Tab
key-ctrl-w = Ctrl+W
key-esc = Esc
key-ctrl-o = Ctrl+O
key-alt-x = Alt+X
key-wheel = Mouse wheel

## The toolbar

toolbar-more = More: theme, language, settings, sessions, updates, keys, about
toolbar-more-tip = Theme, language, sessions, updates, keys, about
toolbar-open = Open…
toolbar-open-name = Open a recording (Ctrl+O)
    .touch = Open a recording
toolbar-open-tip = Ctrl+O, or drop files on the window
export-cancel = Cancel
export-cancel-name = Cancel the export (Esc)
    .touch = Cancel the export
export-parts = { $count ->
    [0] Export
    [one] Export { $count } part
   *[other] Export { $count } parts
}
export-split-tip = Write the kept parts to { $folder }
export-tip-open = Open a recording first
export-tip-busy = Exporting
export-tip-keep = Split the recording and keep at least one part
export-tip-add = Add parts to the join first
export-tip-mismatch = A part does not match the others; remove it first
export-join = Export joined video
export-join-tip = Write the joined video to { $file }
progress-part = Writing part { $index } of { $count }
progress-join = Writing the joined video
progress-elapsed = { $percent } % · { $time } elapsed
progress-name = { $label }, { $percent } percent

## The tabs

tab-close-name = Close V{ $number } (Ctrl+W)
    .touch = Close V{ $number }
tab-close-tip = Close (Ctrl+W)
tab-error = Can't show the picture: { $error }
tabs-scroll = Scroll the tabs
decoding-gpu = decoding on the graphics card
decoding-cpu = decoding in software
# A video's facts in short: 1080p · 60 fps · 14:48
video-short = { $height }p · { $rate } fps · { $length }
# A video's facts: 1920 × 1080 · 60 fps · 14:48.250 · 8.2 GB
video-facts = { $width } × { $height } · { $rate } fps · { $length } · { $size }

## The More menu (⋯)

menu-theme = Theme
menu-follow-windows = Follow Windows
menu-follow-system = Follow the system
theme-light = Light
theme-dark = Dark
menu-language = Language
menu-language-open = Language…
menu-language-windows = Windows display language
menu-language-system = The system's language
menu-remember = Remember settings
menu-remember-tip = Keeps the theme, language, folders, recent recordings, window place and the session (the open videos with their split points, and the join) in mp4splitnjoin.json next to the program. Turning it off deletes that file.
menu-remember-failed = Can't remember settings
menu-export-session = Export session…
menu-import-session = Import session…
menu-updates = Check for updates
menu-keys = Keys
menu-about = About

## Dialogs

dialog-ok = OK
dialog-yes = Yes
dialog-no = No
keys-title = Keys
keys-play = Play or pause (or click the picture)
    .touch = Play or pause
keys-frame = One frame back or forward (one keyframe when cutting at keyframes)
keys-second = One second back or forward
keys-wheel = Over the picture or the buttons under it: the playhead back or forward, a tenth of the strip's length per notch
keys-jump = Previous or next split point, or seam in Join mode (the start or the end when there is none)
keys-split = Split at the frame shown
keys-keep = Keep or skip the part at the playhead
keys-mode = Join mode, or back to Split mode
keys-move = Join mode: move the part at the playhead one place earlier or later
keys-remove = Join mode: take the part at the playhead out of the join
keys-videos = Next or previous video
keys-close = Close the video shown
keys-cancel = Cancel an export, or put back a part being dragged
keys-open = Open recordings (or drop them on the window)
keys-quit = Quit
about-summary = Split MP4 recordings into parts and join parts of them, without re-encoding.
about-story = This project is inspired by MP4Splitter from MP4Tools by Alex Thuering. I used his app a lot over the years to clip OBS and XSplit MP4 recordings for quick, shareable video game session clips with my gaming groups. The unique thing about MP4split at the time was zero transcoding, so you never lost quality on the clips it exported. But Split and Join were separate apps when, in my opinion, they should have been one application; the frame selection was finicky, the scrubber was horrendously laggy, and the UI needed a major overhaul. That's where this project, MP4 Split N Join, comes in. Research-backed UI design, much faster responsiveness, both split and join across multiple videos in one app, and my favorite: no transcoding.
about-source = Source code:
about-support = Support this project:
about-built = MP4 reading and writing, decoding and timing: FilmCraft and craft-libs.
about-fonts = Text: Atkinson Hyperlegible Next, with Noto Sans Arabic, Noto Sans Devanagari and Noto Sans SC; times: Cascadia Mono.
about-decoding = Video decoding: { $how }.
decoding-hardware = hardware ({ $name }), software when it can't
decoding-software = software ({ $reason })
about-licence = Licence: GNU Affero General Public License, version 3 only.
about-warranty = It comes with no warranty. You may share and change it under this licence, whose full text is in Licences and notices.
about-notices = Licences and notices…
licences-title = Licences and notices
licences-intro = MP4 Split N Join is licensed under the GNU Affero General Public License, version 3 only, whose text comes first below. It is built from the software and fonts listed after it, each under its own licence.
agents-failed = Agents can't reach this window

## Opening, closing and exporting

open-title = Open a recording
open-filter = MP4 recordings
open-all = All files
open-failed = Can't open the recording
title-joined = Joined video - { $product }
close-title = Close the video?
close-text = { $count ->
    [one] V{ $number } has { $count } part in the join. Close it and take it out of the join?
   *[other] V{ $number } has { $count } parts in the join. Close it and take them out of the join?
}
replace-title = Replace files?
replace-where = { $count ->
    [one] This file is already in { $folder }:
   *[other] These files are already in { $folder }:
}
replace-ask = { $count ->
    [one] Replace it?
   *[other] Replace them?
}
export-done = { $count ->
    [one] Wrote { $count } file to { $folder } in { $seconds } s. Nothing was re-encoded.
   *[other] Wrote { $count } files to { $folder } in { $seconds } s. Nothing was re-encoded.
}
export-cancelled = Export cancelled. The unfinished file was deleted.
export-failed = Export failed: { $error }

## Sessions

session-export-title = Export the session
session-import-title = Import a session
session-filter = Session files
# the name Export session… offers, before .json: the first video's name
session-file = { $name } session
session-replace = Importing this session closes the open videos and replaces the join. Import it?
session-export-failed = Can't export the session
session-import-failed = Can't import the session
session-incomplete = Some of the session was left out
session-not-found = { $name }: not where the session has it, nor beside the session file.
session-changed = { $name }: changed since the session was saved, or no longer opens.
session-join-left-out = { $count ->
    [one] { $count } part of the join was left out with its video.
   *[other] { $count } parts of the join were left out with their videos.
}
session-not-session = This file is not an MP4 Split N Join session.
session-newer = A newer version of MP4 Split N Join saved this session. Update the program to open it.
session-unreadable = This session file can't be read: { $reason }

## Check for updates

updates-title = Check for updates
updates-checking = Asking GitHub for the latest release…
updates-latest = { $version } is the latest version.
updates-newer = Version { $version } is out; this is { $current }. Download it from its release page:
updates-open = MP4 Split N Join { $version }
updates-none = GitHub has no release yet.
updates-failed = Couldn't ask GitHub: { $reason }. Every release is on the releases page:
updates-releases = Releases

## Sizes and ages

size-gb = { $size } GB
size-mb = { $size } MB
size-kb = { $size } KB
ago-now = just now
ago-minutes = { $count } min ago
ago-hours = { $count } h ago
ago-yesterday = yesterday
ago-days = { $count } days ago

## The empty window, the picture and the right column

drop-title = Drop recordings here
drop-formats = MP4, MOV or M4V. Parts are copied, never re-encoded.
drop-open = Open a recording…
picture-name = Video picture. Click to play or pause.
    .touch = Video picture. Play or pause.
picture-join-name = Joined video picture. Click to play or pause.
    .touch = Joined video picture. Play or pause.
picture-tag = { $time } in { $name }
join-add-hint = Add parts from Join Parts on the right
status-folder = Show in folder
status-play-join = Play the file
status-play-split = Play first file
save-to = Save to
save-change = Change…
save-change-tip = Choose the folder files are written to
save-change-name = Change the Save to folder
recent-title = Recent recordings
recent-empty = Recordings you open appear here.
recent-open = Open { $name }
recent-missing = Not found where it was
recent-opened = { $length } · { $size } · opened { $ago }
column-width-name = Right column width
column-width-value = { $percent } percent

## Playing and moving the playhead

play-pause = Pause (Space)
    .touch = Pause
play-play = Play (Space)
    .touch = Play
second-back = −1 s
second-back-name = Back one second (Shift+Left)
    .touch = Back one second
second-forward = +1 s
second-forward-name = Forward one second (Shift+Right)
    .touch = Forward one second
step-back = Previous frame (Left)
    .touch = Previous frame
step-forward = Next frame (Right)
    .touch = Next frame
step-back-keyframe = Previous keyframe (Left)
    .touch = Previous keyframe
step-forward-keyframe = Next keyframe (Right)
    .touch = Next keyframe
step-back-seams = Previous frame, across seams (Left)
    .touch = Previous frame, across seams
jump-split-back = Previous split point (Up)
    .touch = Previous split point
jump-split-back-tip = Previous split point, or the start (Up)
jump-split-next = Next split point (Down)
    .touch = Next split point
jump-split-next-tip = Next split point, or the end (Down)
jump-seam-back = Previous seam (Up)
    .touch = Previous seam
jump-seam-back-tip = Previous seam, or the start (Up)
jump-seam-next = Next seam (Down)
    .touch = Next seam
jump-seam-next-tip = Next seam, or the end (Down)
time-tip = Type a time and press Enter
time-name = Position
time-join-tip = Type a time in the joined video and press Enter
time-join-name = Position in the joined video
time-of = of { $total }
time-frame = frame { $frame }

## The detail strip under a timeline

span-whole-recording = The whole recording
span-whole-join = The whole joined video
span-seconds = { $count ->
    [1] One second around the playhead
    [2] Two seconds around the playhead
    [5] Five seconds around the playhead
    [10] Ten seconds around the playhead
    [20] Twenty seconds around the playhead
    [30] Thirty seconds around the playhead
   *[other] { $count } seconds around the playhead
}
span-minutes = { $count ->
    [1] One minute around the playhead
    [2] Two minutes around the playhead
    [5] Five minutes around the playhead
    [10] Ten minutes around the playhead
    [20] Twenty minutes around the playhead
    [30] Thirty minutes around the playhead
   *[other] { $count } minutes around the playhead
}
span-hours = { $count ->
    [1] One hour around the playhead
    [2] Two hours around the playhead
    [5] Five hours around the playhead
    [10] Ten hours around the playhead
   *[other] { $count } hours around the playhead
}
legend-playhead = playhead
legend-keyframe = keyframe
legend-split = split
legend-seam = seam
detail-name = { $span }: click or drag to move the playhead; the mouse wheel shows more or less
    .touch = { $span }
detail-join = { $span } in the joined video
mark-split = Split { $time }
mark-seam = Seam { $time }

## Split mode

cut-at = Cut at
cut-exact = Exact frame
cut-keyframe = Keyframe
split-here = Split here
split-here-name = Split here (S)
    .touch = Split here
split-here-tip = Split at the frame shown (S)
split-title = Split Parts
split-count = { $points ->
    [one] { $parts } parts · { $points } split point
   *[other] { $parts } parts · { $points } split points
}
split-none = No split points yet
split-keeping = Keeping { $kept } · { $length } · about { $size }
split-help = Go to a frame and press Split here (S). Each split adds a part; choose Keep or Skip for each.
    .touch = Go to a frame and press Split here. Each split adds a part; choose Keep or Skip for each.
split-chooser-name = Split Parts of V{ $number }; choose another video
chooser-none = no split points
chooser-parts = { $parts } parts, keeping { $kept }
part-skipped = Skipped
part-written = Written
part-writing = Writing { $percent } %
part-waiting = Waiting
part-tag = Part { $n }
part-name = Part { $n }, { $span }: go to its start
time-span = { $from } to { $to }
part-keep-name = Keep part { $n } (K for the part at the playhead)
    .touch = Keep part { $n }
part-kept-name = Part { $n }, kept
part-skipped-name = Part { $n }, skipped
keep = Keep
skip = Skip
parts-remove-after = Remove the split after this part
parts-remove-before = Remove the split before this part
parts-remove-all = Remove all split points
exists-lead = { $count ->
    [one] { $count } file already exists:
   *[other] { $count } files already exist:
}
exists-more = { $first }, { $second } and { $more } more
exists-ask = { $count ->
    [one] Export asks before replacing it.
   *[other] Export asks before replacing them.
}
timeline-whole = Whole recording, V{ $number }
timeline-drag = drag to move the playhead
timeline-parts-drag = { $parts } parts · drag to move the playhead
timeline-view = { $span }: what the strip below shows
timeline-frames = { $length } · { $frames } frames
timeline-here = { $time } · frame { $frame }
timeline-value = { $time }, frame { $frame }
name-value = { $what }: { $value }
timeline-position = Position in the recording

## Join mode

join-title = Join Parts
join-count = { $parts ->
    [one] { $parts } part
   *[other] { $parts } parts
} from { $videos ->
    [one] { $videos } video
   *[other] { $videos } videos
}
join-bar-empty = Nothing yet: open it to add parts of any open video
join-bar-name = Join Parts: open Join mode (J)
    .touch = Join Parts: open Join mode
split-bar-name = Split Parts: back to splitting V{ $number } (J)
    .touch = Split Parts: back to splitting V{ $number }
join-nothing = Nothing added yet
join-summary = { $length } · about { $size }
join-in-order = In the join, in order
join-empty-help = Nothing yet. Each button under Add parts adds that part to the end of the join.
join-add-parts = Add parts
join-retimed = { $rate } fps: { $speed }× speed, no sound
join-mismatch-note = { $why } Joining it would need re-encoding, so Export waits until it is removed.
join-one = One part so far: { $format }. Parts you add must match it to join without re-encoding.
join-match = { $count ->
    [2] Both parts match: { $format }. Joined without re-encoding.
   *[other] All { $count } parts match: { $format }. Joined without re-encoding.
}
join-rate-title = Frame rate of the joined video
rate-lowest = Lowest, { $rate }
rate-highest = Highest, { $rate }
rate-custom = Custom…
rate-custom-name = Custom frame rate, frames a second
unit-fps = fps
join-retime-lead = { $count ->
    [2] Both parts join without re-encoding: { $format }.
   *[other] All { $count } parts join without re-encoding: { $format }.
}
join-retime-group = { $count ->
    [one] { $list } was recorded at { $rate } fps: at { $target } every frame stays and it plays at { $speed }× speed, without its sound.
   *[other] { $list } were recorded at { $rate } fps: at { $target } every frame stays and they play at { $speed }× speed, without their sound.
}
tape-word = NOTICE
tape-hide = Hide this notice
tape-rates = { $which ->
    [lowest] Different frame rates in videos detected, will use lowest: { $rate } fps
    [highest] Different frame rates in videos detected, will use highest: { $rate } fps
   *[custom] Different frame rates in videos detected, will use custom: { $rate } fps
}
tape-rates-action = Choose the frame rate
tape-mismatch = { $count ->
    [one] { $list } does not match the other parts: remove it to export
   *[other] { $list } do not match the other parts: remove them to export
}
tape-show = Show { $name } in Join Parts
join-row-name = { $label }, { $length }: go to it in the joined video
join-row-facts = { $width } × { $height } · { $rate } fps
join-row-remove-name = Remove { $label } from the join
join-row-remove-tip = Remove from the join (Delete for the part at the playhead)
# The right click menu of a row of the join list
join-menu-remove = Remove from the join
join-menu-remove-before = Remove the parts before this one
join-menu-remove-after = Remove the parts after this one
join-menu-remove-all = Remove all parts from the join
add-name = Add { $label }, { $length }
add-name-skipped = Add { $label }, { $length }, skipped in Split Parts
add-name-used = Add { $label }, { $length }, already in the join
add-skipped-tip = { $label } is skipped in Split Parts: choose Keep there to add it
join-earlier-name = Move { $label } earlier (Alt+Left)
    .touch = Move { $label } earlier
join-later-name = Move { $label } later (Alt+Right)
    .touch = Move { $label } later
join-earlier-tip = One place earlier (Alt+Left)
join-later-tip = One place later (Alt+Right)
join-selected = Selected
join-remove = Remove
join-remove-name = Remove { $label } from the join (Delete)
    .touch = Remove { $label } from the join
join-remove-tip = Take the part at the playhead out of the join (Delete)
join-what-empty = Joined video · nothing added yet
join-what = { $count ->
    [one] Joined video · { $count } part · { $length }
   *[other] Joined video · { $count } parts · { $length }
}
join-held = held: mouse wheel scrolls the timeline, Esc puts it back
    .touch = held
zoom-in-tip = Zoom in (mouse wheel away from you)
    .touch = Zoom in
zoom-fit = Fit
zoom-fit-tip = Fit the whole join
zoom-out-tip = Zoom out (mouse wheel toward you)
    .touch = Zoom out
zoom-hint = Mouse wheel zooms; drag a part to move it
    .touch = Drag a part to move it
join-timeline-name = Join timeline: click to move the playhead, drag a part to move it
    .touch = Join timeline
join-timeline = Join timeline
join-scroll = Scroll the join timeline
join-view = The stretch of the join timeline in view
block-at = { $time } in V{ $video }
block-to = to { $time } in V{ $video }
block-from = from { $time } in V{ $video }

## What a recording is, and why a part does not join the others

codec-other = another codec
sound = { $codec } { $rate } kHz { $channels }
sound-mono = mono
sound-stereo = stereo
sound-channels = { $count } channels
format-fps = { $rate } fps
without-video = without video
without-sound = without sound
mismatch-settings = { $name } was recorded with other { $codec } settings than the other parts.
mismatch-settings-video = { $name } was recorded with other video settings than the other parts.
mismatch-facts = { $name } is { $it }; the other parts are { $them }.
mismatch-rate = Only H.264 videos join at different frame rates.

## Why a file cannot be opened, or an export fails

error-no-video = { $file }: the file has no video.
error-no-frames = { $file }: the video track has no frames.
error-nothing-to-copy = The file has no audio or video to copy.
error-file-nothing-to-copy = { $file }: the file has no audio or video to copy.
error-nothing-to-join = There is nothing to join.
error-no-video-to-retime = There is no video to play at another frame rate.
error-format-changes-in-the-part = a track changes format in the middle of the part; that is not supported
error-format-changes-in-a-part = a track changes format in the middle of a part; that is not supported
error-offset = composition offset out of range
error-no-folder = the program's folder is not known
