# Scripts

A script does a whole edit of the multitrack session in one go: loops, conditions, arithmetic,
instead of one change at a time. Scripts are written in **Luau** (a sandboxed Lua). In this round an
AI assistant runs them over MCP (`run_script`); a Script window for you comes in a later version.

- A script works on a **copy** of the session. When it ends without an error, its changes go in at
  once as **one undo step** named after the script (Ctrl+Z takes the whole script back). An error,
  Stop (Multitrack > Stop Script) or a limit changes nothing.
- A **trial run** runs the same script and changes nothing: it lists what would change.
- If you edit the session while a script runs, its result is not applied over your edit: run it again.
- Limits: 10 s of script time, 64 MB of memory, 64 KB of printed text, 200,000 edits.
- Out of reach: files, the network, other programs, loading code, saving, exporting, opening,
  preferences, plug-in scans and the transport. The libraries are `math`, `string`, `table`,
  `utf8`, `bit32` and `buffer`; `os` has only `os.clock()`. `math.random` starts from the run's seed
  (the same seed gives the same numbers; `math.randomseed(n)` starts again).

Units are those of AudioCraft everywhere: **seconds**, **dB**, pan **-100** (left) to **100**
(right). Values outside a setting's range are brought into it, as the assistant's tools do; NaN,
infinite or huge values are refused. A wrong name gives an error with its line and, where it can,
"did you mean". Tracks, clips, groups and effects are handles: they stay the same thing when other
things change around them.

The examples below run (a test runs each one) on a session with the tracks Drums, Bass, Vocals
and Guitar, each with clips, and a bus called Reverb.

## The session: `session`

| Function | What it does |
|---|---|
| `session.tracks()` | every track, top to bottom |
| `session.track(n)` / `session.track("Name")` | track number n (1 is the top one) or the track called Name |
| `session.add_track{name=, stereo=, bus=}` | a new track at the bottom (stereo unless `stereo = false`; a bus with `bus = true`) |
| `session.clips()` | every clip of every track |
| `session.groups()` / `session.group("Name")` | the track groups / the group called Name |
| `session.group_tracks({t1, t2, ...}, "Name")` | group those tracks (they come together at the first one's place) |
| `session.markers()` | the markers, each `{name=, time=}` |
| `session.add_marker(time, "Name")` | a marker (the name may be left out) |
| `session.selection()` | the time selection's start and end, or nil |
| `session.set_selection(a, b)` / `session.set_selection()` | select a..b / select nothing |
| `session.playhead()` / `session.set_playhead(t)` | where the playhead is / move it |
| `session.tempo()` / `session.set_tempo(bpm)` | the metronome's tempo (20..400) |
| `session.length()` / `session.rate()` | the session's length in seconds / its sample rate |
| `print(...)` | text in the script's output |

```lua
for _, t in session.tracks() do
  print(t.index, t.name, #t:clips() .. " clips")
end
print("length", session.length(), "s at", session.rate(), "Hz")
```

## Tracks

Fields (read, and set unless marked): `name`, `color` (`{r=, g=, b=}`), `volume` (dB), `pan`,
`mute`, `solo`, `group` (a group, its name, or nil), `output` ("Master", "None" or a bus's name);
`id`, `index` and `bus` are read only.

| Method | What it does |
|---|---|
| `t:clips()` | its clips |
| `t:remove()` | delete the track |
| `t:move(n)` | move it to place n |
| `t:add_effect("Name")` | add an effect (the names of the Effects menu); returns the effect |
| `t:effects()` | its effects, in order |
| `t:send(bus, db, pre_fader)` / `t:send_off()` | send to a bus (a bus track or its name; level and pre-fader may be left out) / switch the send off |
| `t:volume_points()` / `t:pan_points()` | its automation, each point `{time=, value=}` |
| `t:set_volume_points(pts)` / `t:set_pan_points(pts)` | replace the automation (points as `{time, value}`) |
| `t:add_volume_point(time, db)` / `t:add_pan_point(time, pan)` | add one point |
| `t:clear_volume_points()` / `t:clear_pan_points()` | take it away |

```lua
local drums = session.track("Drums")
drums.volume = -3
drums.pan = -20
drums.color = {r = 200, g = 120, b = 40}
local fx = drums:add_effect("Parametric Equalizer")
print(fx.name, fx.index)
session.track("Vocals"):send("Reverb", -12)
drums:add_volume_point(0, 0)
drums:add_volume_point(4, -6)
```

## Clips

Fields: `name`, `start` (setting it moves the clip), `gain` (dB), `pan` (the clip's own pan),
`fade_in`, `fade_out` (seconds), `mute`; read only: `id`, `length`, `finish` (its end), `track`.

| Method | What it does |
|---|---|
| `c:move(start, track)` | move it (to another track too: a track or its name; may be left out) |
| `c:split(time)` | cut it in two at `time`; returns the right-hand part |
| `c:copy(start, track)` | a copy at `start` (on `track`, or its own); returns the copy |
| `c:remove()` | delete it |

A clip in a clip group moves with its group and is not removed alone, as in the editor.

```lua
local c = session.track("Bass"):clips()[1]
c.gain = -2
c.fade_in = 0.05
local right = c:split(c.start + c.length / 2)
right:copy(right.finish + 1)
print(c.name, c.length, right.length)
```

## Track groups

Fields: `name`, `color`, `folded`, `mute`, `solo` (the group's mute and solo act on all its
tracks); `id` is read only. Methods: `g:tracks()`, `g:ungroup()` (the tracks stay).

```lua
local g = session.group_tracks({session.track("Drums"), session.track("Bass")}, "Rhythm")
g.color = {r = 90, g = 120, b = 210}
for _, t in g:tracks() do print(g.name, t.name) end
```

## Effects

Fields: `name` and `index` (read only), `enabled`, `mix` (0..1). Methods: `e:params()` (each
`{name=, label=, value=, min=, max=}`), `e:get("name")`, `e:set("name", value)`.

```lua
local e = session.track("Guitar"):add_effect("Delay")
local first = e:params()[1]
print(first.name, first.value, first.min, first.max)
e:set(first.name, first.min)
e.mix = 0.3
```

## Examples

Fade every clip shorter than a second:

```lua
for _, c in session.clips() do
  if c.length < 1 then
    c.fade_in = c.length / 4
    c.fade_out = c.length / 4
  end
end
```

Vary the gain and pan of the clips on one track:

```lua
math.randomseed(7)
for _, c in session.track("Drums"):clips() do
  c.gain = -6 + math.random() * 6
  c.pan = math.random(-40, 40)
end
```

Group tracks by name (every track whose name starts with "Gu" or "Vo" goes into "Melody"):

```lua
local melody = {}
for _, t in session.tracks() do
  local start = string.sub(string.lower(t.name), 1, 2)
  if start == "gu" or start == "vo" then
    table.insert(melody, t)
  end
end
if #melody > 0 then session.group_tracks(melody, "Melody") end
```

A left-right pan automation every 2 s:

```lua
local t = session.track("Guitar")
local pts = {}
local left = true
for time = 0, math.max(session.length(), 8), 2 do
  table.insert(pts, {time, left and -80 or 80})
  left = not left
end
t:set_pan_points(pts)
print(#t:pan_points() .. " pan points")
```

Markers at every clip start of one track, and a selection over the first four seconds:

```lua
for i, c in session.track("Vocals"):clips() do
  session.add_marker(c.start, "Vocal " .. i)
end
session.set_selection(0, 4)
```

Errors name the line, and say "did you mean" where they can:

```text
session.track("Drms")   -->  line 1: no track is called 'Drms' (did you mean 'Drums'?)
```
