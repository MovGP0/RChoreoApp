# Timestamp Synchronization Scenarios

## Purpose
This document defines all synchronization scenarios for the current/selected timestamp represented by the `SliderWithTicks` control.

## Core Concepts
- `Current timestamp`: the active timestamp value shown by the audio slider (`audio_position` / `AudioPlayerViewModel.position`).
- `Selected scene`: the scene selected in the scenes list (`GlobalStateModel.selected_scene`).
- `Floor scene`: the scene context used by floor rendering (current selected scene + adjacent scenes).
- `Interpolated positions`: dancer positions rendered between current and next timestamped scenes based on current timestamp.

## Main Data Flows
- Audio actor -> Audio player view model -> Slider UI.
- Slider UI -> Audio player view model -> Scene selection behavior (timestamp window) -> Floor redraw.
- Scenes list selection -> Selected scene -> Slider timestamp update -> Floor redraw.
- Floor rendering -> selected scene + current timestamp -> interpolated positions + paths.

## Source-of-Truth Rules
- Slider value is the UI representation of current timestamp.
- Audio actor position is authoritative while playing, unless temporarily gated by pending seek/drag logic.
- Selected scene is authoritative for floor scene context when user explicitly selects a scene.
- Interpolation uses current timestamp against valid `(current_scene.timestamp, next_scene.timestamp)` range where `next > current`.

## Scenario Matrix

### 1. Audio playback updates timestamp (no user drag)
- Trigger: audio actor position changes while playing.
- Expected:
- Slider moves to actor timestamp.
- `SelectSceneFromAudioPositionBehavior` may switch selected scene when timestamp enters a valid scene window.
- Floor redraw occurs and positions interpolate for the active timestamp.

### 2. User drags slider thumb
- Trigger: pointer down + move + up on slider thumb.
- Expected during drag:
- Slider visual value follows pointer continuously.
- `position_changed` events are emitted continuously.
- Floor updates continuously to interpolated positions for drag timestamp.
- Scene selection updates continuously to the scene preceding/in-range for drag timestamp.
- Expected on drag complete:
- Seek is applied.
- Pending seek guard prevents immediate snap-back from stale actor position.
- If playback was active before drag, playback resumes.

### 3. User drags slider track (not thumb)
- Trigger: pointer down/move/up on slider track.
- Expected:
- Same as thumb drag behavior (continuous updates + final seek on release).
- No jump to `0` or previous position.

### 4. User clicks slider once (no drag)
- Trigger: pointer down/up at target timestamp.
- Expected:
- Slider moves to clicked timestamp.
- Seek is applied once.
- Scene and floor update to clicked timestamp.

### 5. User selects a scene with timestamp from scene list
- Trigger: `scenes_select_scene(index)`.
- Expected:
- Selected scene text/details update.
- Slider is set to selected scene timestamp.
- Audio player seek is applied when seek is available.
- Floor scene switches to selected scene context.
- Floor positions render for that timestamp (interpolated if next scene is timestamped and valid).

### 6. User selects a scene without timestamp
- Trigger: scene selection where `timestamp == None`.
- Expected:
- Selected scene text/details update.
- Slider remains unchanged.
- Floor scene updates to selected scene (non-interpolated positions unless current timestamp still produces valid interpolation in selected context).

### 7. Timestamp before first timestamped scene
- Trigger: slider/audio timestamp less than first valid timestamp.
- Expected:
- No automatic scene switch unless explicitly defined by behavior rules.
- Floor should still render selected scene context; interpolation disabled when no valid range.

### 8. Timestamp between two valid timestamped scenes
- Trigger: `current_timestamp <= t <= next_timestamp` with `next > current`.
- Expected:
- Selected scene should be the current scene of that range (scene before/floor of the range).
- Floor positions interpolate between current and next scenes with percent:
- `percent = (t - current) / (next - current)`.

### 9. Timestamp exactly on boundary
- Trigger: `t == current_timestamp` or `t == next_timestamp`.
- Expected:
- At `current`: interpolation percent `0%` and current scene selected.
- At `next`: selection behavior must be deterministic (current window end-inclusive currently), and floor must not flicker.

### 10. Invalid timestamp pair in scene sequence
- Trigger: next scene missing timestamp or `next <= current`.
- Expected:
- Scene auto-selection for that pair is skipped.
- Interpolation is disabled for that pair.
- Floor renders non-interpolated selected-scene positions for affected dancers.

### 11. Seek not available
- Trigger: slider change when `audio_player.can_seek == false`.
- Expected:
- Slider value can still represent desired timestamp in UI state.
- No player seek call.
- Floor/scene updates may still follow slider timestamp events if emitted.

### 12. Playback + manual scene selection race
- Trigger: user selects scene while audio is playing and actor updates continue.
- Expected:
- Scene selection updates slider timestamp and applies seek.
- Pending seek guard prevents immediate overwrite by stale actor sample.
- Final steady state converges: actor position, slider value, selected scene, floor positions.

### 13. Playback of an imported choreography with clock timestamps
- Open a file with identical opening positions at `00:00:00.0000000` and `00:00:05.8000000`, then a spline to the next position at `00:00:21.5000000`.
- The dancer holds still until 5.8 seconds, reaches the spline midpoint at 13.65 seconds, and arrives at the next position at 21.5 seconds.
- Playback and seeking preserve the original scene timestamps and positions.
- Covered by `playback_follows_imported_clock_timestamps_through_a_hold_and_spline`.

### 14. Starting the app with a choreography and linked music
- When a file opens before the first frame, initialization keeps the loaded music controls visible and preserves the imported timestamps.
- Covered by `startup_keeps_the_audio_panel_and_timestamps_for_an_external_file`.

### 15. Dancer orientation during playback and seeking
- A position's optional `O` is the direction of the dancer's chest in degrees. Zero faces the audience at the bottom of the floor. Positive angles turn clockwise on screen.
- The long axis of the ellipse follows the shoulders. A round head sits slightly towards the chest and the number stays upright. A single circle indicates unknown body orientation.
- The optional `HeadAngle` is the signed head turn in degrees relative to the chest. Negative turns look to the dancer's left, positive turns to their right. A nose shows the gaze at `O + HeadAngle`. Explicit zero means straight ahead. Without a recorded head angle the head has no nose. Without `O` there is no absolute facing to draw.
- Formation head turns stop at 90° to either side of the sternum. Limit both cues before interpolating, including when seeking. Preserve the original file values until the dancer is edited. Covered by `formation_head_turns_are_limited_before_interpolation`.
- Two known head turns interpolate through the signed range independently of the body, so a turn from −90° to +90° passes through center. The same timing and missing-cue rules apply as for the body.
- Match dancers by identity, even when partners share a number. Between two known angles, turn along the shortest arc using the same progress as the position. Hold a known angle until a missing cue, and introduce a newly known angle at its cue.
- Covered by `imported_facings_rotate_independently_of_travel_and_keep_labels_upright`.

### 16. Editing the selected scene on the floor
- Head position is the only tool for changing where a dancer looks. It saves the head turn relative to the body. The toolbar shows the current mode as an SVG button. Its overlay lists all eight modes with icons and labels, marking the current choice. Selecting a mode changes the tool and closes the overlay. Escape, Cancel and tapping outside dismiss it without changing the tool or editing the floor.
- The toolbar folder opens a separate overlay for choreography (.choreo), archive (.zip), music (.mp3) and floor plan (.svg). Each choice invokes its own picker once. Save opens a separate toolbar overlay with choreography (.choreo) and archive (.zip) options.
- Saving a choreography chooses a new destination and makes the saved file current. Exporting an archive snapshots the current edits without changing the open file. It includes available MP3 and SVG files beside the choreography, using a relative MP3 reference. Opening a ZIP requires one choreography. Regular Save replaces the choreography under its original entry name, preserving other files, folders and the original MP3 and SVG even when their temporary copies are unavailable. Selecting a different MP3 or SVG replaces just that asset on the next save, or adds it if absent. Its MP3 and floor plan are optional and load directly from the archive. Save and Ctrl+S or Command+S target the original file in its original format. Unrelated paths from the original computer are ignored. Cancel leaves files and state alone. On the web the selected MP3 is loaded into the browser audio player, and the playback clock uses its media position and duration.
- In Body orientation or Head position mode, pause playback and drag from a dancer in the direction the chest or nose should point. The floor shows the selected scene's stored positions for editing. A head turn requires a known body orientation.
- Double-tap the same dancer to clear just the active angle. Clearing the body hides the head without erasing its relative turn.
- Dragging a dancer in these modes keeps their coordinates and the viewport fixed. Saving and reopening preserves the edited angles.
- Covered by `touch_drag_and_double_tap_edit_only_the_active_dancer_angle`.

### 17. Editing a dancer’s outgoing movement spline
- With playback paused, Movement spline shows outgoing paths. Selecting a dancer reveals two hollow handles in that dancer’s colors. Clicking or tapping empty floor clears the selection. Hidden handles cannot be dragged.
- Dropdown clicks and scrolling belong to the menu. A release outside the floor ends a pan. In edit modes a drag on a dancer belongs to the active tool.
- Pause on a scene and select a dancer. Match the destination by identity in the immediately following scene, including non-export cues. A missing destination has no editable spline.
- Display cubic controls B and C without writing anything on selection. A straight line starts with controls at one third and two thirds. Elevate a quadratic to its exact cubic equivalent on the first edit.
- Dragging a handle adjusts only the selected dancer’s outgoing curve. Keep both key positions, timing, facing and the partner’s track fixed. Double-tap the dancer to restore straight-line movement.
- Pan with a finger on the background or the middle mouse button in the editor. Primary mouse drags pan only in View. Pinch or scroll to zoom. Project controls from floor coordinates every frame. Navigation must never change stored geometry.
- Saving and reopening preserves the edited trajectory. Playback uses the same curve as the preview. Covered by the movement spline tests in `choreo_main_runtime_api_spec.rs`.

## Floor Update Requirements
- Floor redraw must happen on:
- Scene selection change.
- Timestamp change relevant to interpolation.
- Layout/bounds changes.
- Floor render input must include:
- Selected scene + adjacent scenes.
- Current timestamp.
- Validity of current/next timestamps.
- Calculated interpolation percent and interpolated dancer positions.

## Tracing Requirements (OTEL)
- Scene event/behavior spans should include:
- Command enqueue/handle for scene select.
- Position-driven scene-select decisions.
- Reload/load/open/save behavior handling.
- Core attributes:
- scene id/index.
- timestamp seconds (when present).
- success/failure.
- selection changed flag.
- count attributes (scenes, candidates) where relevant.

## Consistency Invariants
- Slider, selected scene, and floor must never diverge for more than one UI tick after a handled user action.
- A user-driven slider timestamp change must always be visible in floor interpolation and scene selection outcome.
- A user-driven scene selection with timestamp must always be visible in slider position and floor scene/positions.
