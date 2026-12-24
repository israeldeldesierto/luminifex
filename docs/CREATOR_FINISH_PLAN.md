# Plan: finishing the Creator (2026-12-13)

> Status: **plan only.** Written by Opus after a full sweep of the Creator; executed by Sonnet, one task at a time. The decisions marked **(D)** wait for the author; everything else is closed. When this plan is done, `CREATOR_PLAN.md` says "the Creator is finished".

## Why

The Creator is built. Blocks A–D of `CREATOR_PLAN.md`, almost all of E, `CAZA_PLAN.md`, `DICTIFEX_PLAN.md` and the Arena redesign (`ARENA_PLAN.md`) are in the code. The workspace is green: 1408 tests pass without hardware, and the recorder's GPU tests last passed 70 of 70. What is missing to call it finished:

1. **One task of code and documents (E-3)**, plus a mistake in it found by the sweep.
2. **Three known defects** left open by the hunting plan.
3. **The author's tests with the real app.** This is the biggest risk. `Videos\Luminifex` holds two clips from 2026-12-08 and **no take**. PAUSA D, PAUSA E, Caza 3.1 and 3.2, Dictifex 0.3 and everything that needs the M50 cable are still open.

This plan closes 1 and 2 with code, and turns 3 into **one checklist the author can run in an hour**, with a tool that checks each folder for them.

## Where we are (checked on 2026-12-13)

| Area | State |
|---|---|
| `toma.json` contract | `from_json` ignores unknown kinds and refuses a newer `version` (done in Dictifex 2.0). **Still missing from E-3:** the examples `clip.json` and `toma-cortada.json`, their three tests, and the written contract |
| Contract, rule 7 | E-3 says "the sounds are WAV, 48 kHz, stereo, 16 bits". **False since Dictifex:** in the real clip `2026-12-08 19-39-02 Clip`, `audio-mic-limpio.wav` is **mono, 24 bits, `WAVE_FORMAT_EXTENSIBLE` (0xFFFE)**. `toma.json` says `channels: 1` but has no bit depth. Dictifex's report (`dictifex-process.json`) does not say the bit depth either |
| Stopping a take from the replay | `ActiveRecording::finish` (`luminifex-platform/src/recording.rs`) calls `catch_up(Duration::MAX)`, so it writes **all** the footage still owed **on the recorder thread**. If the take is stopped in its first seconds, the replay stops taking pictures until that is done. The camera's `TakeFile` (`recorder/camera_video.rs`) closes the same way on the camera thread. This is the "known limit of 2.3" in `CAZA_PLAN.md` |
| A take's log | A clip leaves `clip saved: …` (`recording.rs`: `clip_log_line`). **A take leaves nothing** unless it fails, so the 20 lost pictures seen once in Caza 2.3 cannot be traced in real use |
| Old badge | `rec::trouble_label` and the `trouble` argument of `rec::draw` (`luminifex-ui/src/rec.rs`) are **dead code**. The only caller (`apps/luminifex/src/shell/window.rs`) passes `None`, and the amber fault notice (`arena/fault.rs`, Arena 3.2) replaced them |
| Keyboard | Every clickable control of `creator/` also asks for focus (`ui.focus.state` and `take_press`). No test keeps it that way: the Arena test `every_control_is_reachable_with_the_keyboard` was never written |
| Real use | Two clips, both without a camera: one of 9.5 s at 40 Mbps, and one of 120 s whose `juego.mp4` weighs 4 MB (about 0.3 Mbps). That is probably a still picture, but nobody has checked |

## Decisions

### Closed (planner)

| | Question | Decision |
|---|---|---|
| P1 | How does the contract describe the cleaned voice's format? | **No new field.** Rule 7 becomes: every sound is PCM WAV at 48 kHz, and its channels and bit depth are those in the file's header. Today Luminifex writes 16-bit stereo and Dictifex writes 24-bit mono (`WAVE_FORMAT_EXTENSIBLE`). An editor reads the header. `channels` in `toma.json` stays a hint. `VERSION` stays 1 |
| P2 | Where does the contract live? | A new English document, `docs/TAKE_CONTRACT.md`, because Motifex and other editors will read it from the public repository. `FEXARIUM_PLAN.md` (Spanish, older) only links to it. This replaces E-3's "new section in `FEXARIUM_PLAN.md`" |
| P3 | How does a take from the replay close without freezing the replay? | **In slices, on the same thread.** No new thread: `Mp4Remuxer` holds Media Foundation objects that today only move between threads by being created on them. After a stop, the recording moves to a "closing" slot. Each pump writes `CATCH_UP` worth of the backlog, as it does while recording, and the file is finished when the backlog is empty. New pictures go only to the replay. The camera does the same on its thread |
| P4 | What does the interface show while a take closes? | The state stays `Recording` and the clock stops at the take's length. Nothing new is drawn: closing lasts a few seconds at most (180 s of footage were written in 5.2–7.3 s by Caza 1.1). Record cannot start another take until it is `Idle` |
| P5 | Is the old badge deleted? | Yes: `trouble_label`, the `trouble` argument and the tests about it. Arena 3.2 already decided the fault notice replaces it |
| P6 | Does the plan change what the Creator does? | No. No new feature, setting or dependency. Bigger work waits for its own plan: block F (stream and record by parts at once), the multistream plan, and anything else the author wants |

### For the author (D) — answered at PAUSA 1

| | Question | Recommendation |
|---|---|---|
| D1 | Saving a clip raises memory by +122 to +212 MB. The budget in `CAZA_PLAN.md` was +100 MB; it was +1500 MB before Caza 1.1 | **Accept, and set the budget to +250 MB.** The extra is the two sounds (70 MB) and the pictures the replay lets go while a clip still uses them. Lowering it means writing the sounds in pieces, which is a plan of its own |
| D2 | Dictifex is slightly slow: cleaning 10 min takes 5.2 s (limit 5) and 60 min takes 31 s (limit 30) | Accept |
| D3 | Cleaning with Dictifex made `luminifex.exe` 156 KB bigger (3 %; limit 30 KB) | Accept. Going below that means calling `CreateProcessW` by hand |
| D4 | Dictifex 0.2.0 has no tag or release yet. Without it, choosing Dictifex says "Install Dictifex" | The author tags it and installs it with Fexarium **before** session 5.1, so Dictifex 0.3 can be tested there |

## How to work (Sonnet: read it all before the first task)

1. Read the `fexarium-rust` skill, `ARCHITECTURE.md`, rules R1–R14 of `CREATOR_PLAN.md`, and the decisions above. For idiomatic Rust, `rust-best-practices`; when they clash, `fexarium-rust` wins.
2. At the start of each session: `git status`, `git log --oneline -15` and the **State** section at the end. The next task is the first one without ✅, skipping 👤 tasks.
3. **One task = one commit + push** to `luminifex` (the branch of this repo; `migration/rust` no longer exists). Messages in English, in the style of `git log`, with the `Co-Authored-By` line the system gives. Add files by name, never `git add -A`.
4. Before every commit, all green: `cargo fmt --all -- --check`, then `cargo clippy --workspace --all-targets -j 4 -- -D warnings` and `cargo test --workspace -j 4`, both with `LUMINIFEX_NO_HARDWARE=1`. The author is usually playing.
5. **Do not open the app with a capture card.** Screenshots only through `tools/ui_shots.ps1`, which uses the test pattern (`--test-pattern --ui-preview`).
6. **🖥** marks tests that use the GPU's encoder. With `LUMINIFEX_NO_HARDWARE=1` they skip themselves, so green does **not** run them. Run them only with the author's permission, **in series**: `cargo test -p luminifex-platform -j 4 recorder -- --test-threads=1`. Until then, write `pending 🖥: <test>` in State. The probe (`save_probe`) is 🖥 too.
7. **👤** marks what only the author can do. Sonnet prepares it and writes the results the author gives into State.
8. **Decisions are taken: do not change them.** If a step is impossible, contradicts the code, or fails twice the same way, **stop** and write in State `Blocked (date, task): what was tried, what happened, options`.
9. **Do not weaken or delete a test to make it pass.** The only exceptions are listed under "Tests that change" in each task.
10. No new dependencies. Texts in `i18n/strings.rs`, in English and Spanish. No logic in `main.rs`. At most 400 lines of production code per file (`architecture.rs` checks it): new code goes into new files.
11. When a task is done, in the same commit: mark it ✅ and write its new tests into State. At each PAUSA: **stop** and sum up in 5 lines what changed and what the author must look at.

## Blocks

### Block 0 — The plan

#### 0.1 Commit the plan

- A commit with only this file, plus one line at the end of State in `CREATOR_PLAN.md`: `2026-12-13 (planner): the rest of the Creator is in CREATOR_FINISH_PLAN.md`.

### Block 1 — The contract (finishes E-3)

#### 1.1 The examples and their tests

**Files:** new `crates/luminifex-domain/tests/data/clip.json` and `tests/data/toma-cortada.json`; `crates/luminifex-domain/src/take.rs` (tests only, and the comment on `VERSION`).

- `clip.json`: a 32 s clip with `closed: true`. Tracks:
  - the game (1920×1080, 60 fps, 40 Mbps);
  - the camera, with `start_ms: 4200` and `offset_ms: -120`;
  - both sounds;
  - a `mic_clean` track with `channels: 1` and `made_with: "dictifex 0.2.0 noise=medio echo=no voice=natural target=video"`, placed like the microphone.
- `toma-cortada.json`: a take with `closed: false`. Tracks: `juego.mp4`, then `juego (part 2).mp4` with its own `start_ms` and a resolution change (1920×1080, then 1280×720), the camera, and **only** `audio-juego.wav` (the microphone was never heard).
- First check how the second video of a take is really named: `recorder/take.rs` and `RecordTarget::video_path`. If it is not `juego (part 2).mp4`, the example uses the real name and State says so.
- The comment on `VERSION` keeps its rule, and adds: "the bit depth and channels of a sound are those of its file (`TAKE_CONTRACT.md`, rule 7)".

**New tests** (`take.rs`):
- `a_clip_is_read_like_a_take`: `clip.json` is read; camera at 4200/−120; `mic_clean` has `channels: Some(1)` and its `made_with`.
- `a_take_cut_short_is_read_with_its_parts`: two `GameVideo` tracks in order, each with its size; `closed == false`; no `MicAudio`.
- `reading_and_writing_a_manifest_loses_nothing`: for `toma.json`, `clip.json` and `toma-cortada.json`, reading, writing and reading again gives the same `TakeManifest`, and the written JSON equals the file as a `serde_json::Value`.

**Tests that change:** none.

#### 1.2 `docs/TAKE_CONTRACT.md` (P1, P2)

**Files:** new `docs/TAKE_CONTRACT.md`; `docs/FEXARIUM_PLAN.md` (one line); `README.md`; `ARCHITECTURE.md`.

- Title: "The take contract (`toma.json`, version 1)". It covers:
  - what a take and a clip are;
  - the folder names (`… Toma`, `… Clip`);
  - the file names (the constants of `take.rs`);
  - a table of every field of `TakeManifest` and `TakeTrack`: name, type, when it is present, and meaning;
  - the known `kind`s, including `mic_clean`;
  - that `clip.mp4` is not a track;
  - a link to the three examples.
- The rules for an editor. **Check each one in the code before writing it.** If one is not true, that is a blocker:
  1. Each file goes at `start_ms + offset_ms`. Names are relative to the folder.
  2. A clip and a take are the same thing. A track that is missing does not exist: do not look for its file. A WAV may be on disk without a track (a take cut short); the manifest decides.
  3. An unknown `kind` is ignored. A `version` newer than known is refused with a message.
  4. Several videos of the same `kind` are parts: the resolution changed. There may be a gap between two.
  5. `fps` is nominal: each picture carries its own duration. A picture may last seconds (the signal dropped). The camera's first picture may last up to 1.1 s more (`OPENING_GAP`). The game is recorded at 60 fps at most.
  6. `closed: false` is a take that did not end well. Its videos open up to the last fragment written. `duration_ms` may be short, so the length of each file decides.
  7. **(P1)** Sounds are PCM WAV at 48 kHz, with silence where nothing was heard. Channels and bit depth come from each file's header: Luminifex writes 16-bit stereo, Dictifex 24-bit mono as `WAVE_FORMAT_EXTENSIBLE`. Videos carry no sound.
  8. `audio-mic.wav` is never changed. `audio-mic-limpio.wav` sits beside it, at the same place.
- `FEXARIUM_PLAN.md`, in the Motifex line: replace the sentence on `toma.json` with a link to `TAKE_CONTRACT.md`.
- `README.md`, inside "What is inside a take or a clip": one line linking to the contract.
- `ARCHITECTURE.md`: `take_trouble`, `take_watch`, the amber fault notice (`arena/fault.rs`), and a link to the contract.

**Tests:** none. **Done when:** each rule is followed by the file or function that makes it true (for example "(`take.rs`: `from_json`)").

### Block 2 — Tools for the author's session

#### 2.1 `tools/check_take.py`

**Files:** new `tools/check_take.py`; new fixtures in `tools/data/check/` (small, made by hand); `tools/mp4_times.py` (only if a function has to be made importable).

- Usage: `python tools/check_take.py FOLDER [FOLDER…]`, or `--all PARENT` to check every take and clip folder inside it, newest first. It **only reads**.
- For each folder it prints one block. Each line is `OK`, `WARN` or `FAIL`:
  - `toma.json` is read, and `format` and `version` are right. `closed` is printed (`WARN` if false).
  - Each track's file exists (`FAIL` if not).
  - **Real length** of each file: for an MP4, the sum of sample durations (reuse `mp4_times.py`); for a WAV, from its header. Parse the header by hand: `fmt` 1 and 0xFFFE, 16 and 24 bits. Python's `wave` module only reads the first one before 3.12. `WARN` if a file differs from its `duration_ms` by more than 50 ms.
  - **End alignment:** each track ends at `start_ms + offset_ms + real length`. Print the spread between the earliest and the latest end. `OK` up to 50 ms, `WARN` up to 200 ms, `FAIL` above. Video parts count as one track ending where the last part ends.
  - **Pictures:** samples in each MP4 against `real length × fps`. Print how many are missing (`WARN` above 1 %). Print the longest picture (a signal drop).
  - **Bitrate:** real Mbps of each video against `bitrate_mbps`. Below 10 %, `WARN: the picture was almost still` (that is the 4 MB clip of 2026-12-08).
  - **Sounds:** sample rate 48000 (`FAIL` otherwise), channels and bits as read. `mic_clean` lasts what `mic_audio` lasts (±50 ms).
  - `clip.mp4`, if it is there: its length against the game's (±100 ms).
- Exit code: 0 when everything is `OK` or `WARN`, 1 with a `FAIL`, 2 when a folder cannot be read.
- Fixtures: three folders, each with its manifest and tiny real files. Make them with Python, and write the script that makes them into the fixtures' folder:
  - `good`: 1 s of silence as 16-bit stereo and 24-bit mono WAVs, and a short MP4 copied from `tools/data/a` if one is there;
  - `missing`: a track without its file;
  - `misaligned`: a WAV 300 ms shorter.

**Done when:**
- the three fixtures give exit codes 0, 1 and 1;
- `--all "%USERPROFILE%\Videos\Luminifex"` reads the two real clips, and its output is pasted into State (read only, nothing written there);
- the docstring explains every line.

#### 2.2 The Creator's gallery

**Files:** `tools/ui_shots.ps1`.

- New parameter `-Only <prefix>`: only the views whose name starts with it.
- New views:
  - `creator-half` at `1280x1392`. Check with `creator/layout.rs: is_half` that this size really gives the half-screen arrangement. If it does not, pick the closest size that does, and write it down.
  - `creator-smallest` at `960x664`.
  - `creator-half-recording` (`--demo recording` at the half size).
- Run `cargo build -p luminifex`, then `tools\ui_shots.ps1 -Out design\shots\creator-final -Only creator`. **Do not commit the PNGs** (`design/shots` is not tracked).

**Done when:** no `MISSING`, and State lists the shots the author must look at in PAUSA 1.

### Block 3 — The known defects

#### 3.1 Stopping a take from the replay does not freeze the replay (P3, P4)

**Files:** `luminifex-platform/src/recording.rs`; `recorder/session.rs` (or a new `recorder/closing_take.rs` if `session.rs` goes over 400 lines); `recorder/camera_video.rs`; `recorder/take_camera.rs` if it waits on the camera; `examples/save_probe.rs`; new tests in `recorder/take_tests.rs` or a new `recorder/take_close_tests.rs`.

- `ActiveRecording` gains `is_caught_up() -> bool` (the backlog is empty). `finish` stays as it is: it is still right when nothing is owed, and on drop.
- `RecCtx` gains `closing: Option<Closing>`. A `Closing` holds the `ActiveRecording`, the `EndReason`, and whether the take also ends.
- `rec_stop`:
  - **with** something owed: the recording moves to `closing` and the camera is asked to stop as today;
  - **without** anything owed: it behaves as today.
- `rec_pump`, while `closing` exists:
  - calls `catch_up(CATCH_UP)` and pumps its audio without `flush`;
  - once caught up, calls `rec_finish` with what `Closing` kept, so `rec_end`, the result and the `Idle` state go in the same order as today;
  - an error goes to `rec_fail` as today.
- New pictures from the encoder **never** go to a closing recording. Check where `runner.rs` hands frames to `rec.active`: it already only does so with `active`.
- `rec_commands`: a `Start` while `closing` is there is **kept** in the queue (put it back at the front) until closing ends. It is not dropped. `Stop` while closing does nothing.
- `rec_seconds` stays at the take's length while closing.
- The **take's sounds** (`ActiveTake::finish`) close when the video does, as today.
- **Camera** (`camera_video.rs`, `TakeFile`): the same idea on its thread. `finish_take` keeps the file in a `closing` slot when `catch_up` has not caught up. Each picture of the camera thread writes `CATCH_UP` more, and it is closed when caught up. `link.close()` is called only then: the recorder waits on it today (check `take_camera.rs: finish` and its time limit; the limit must stay above the worst closing, about 10 s for 3 minutes).
- `save_probe.rs` gains the mode `take-early`: a take from the replay with the whole buffer, stopped **1 s** after it starts. It prints:
  - how long closing took;
  - the **longest pause of the replay**: the largest gap between the timestamps of two consecutive pictures that entered the ring, read through `buffered_seconds` sampled every 5 ms, or through an equivalent public reading that already exists. Do not add an API only for this; if none exists, a blocker;
  - the pictures dropped.

  It repeats the measure **5 times**, and does the same with the existing mode `take`.

**New tests:**
- 🖥 `stopping_a_take_from_the_replay_at_once_keeps_the_replay_moving`: 30 s of replay, a take from it, stop after 0.5 s. During closing the replay keeps getting pictures (no gap above 100 ms). The take's `juego.mp4` lasts what it should (±50 ms).
- 🖥 `a_take_asked_while_the_last_one_closes_starts_after_it`: the second take exists, starts after the first one is closed, and both have their manifests.
- 🖥 `the_cameras_file_also_closes_in_slices`: the same with a camera; `camara.mp4` ends with the game (±40 ms, as in `the_camera_starts_with_the_game_and_lasts_the_same`).
- 🖥 `a_take_that_owes_nothing_closes_as_before`: an ordinary take (not from the replay) gives the same result and order of events as today.

**Tests that change:** none.

**Budgets** (from the probe, in State): with `take-early`, the longest pause of the replay is ≤ 50 ms, and 0 pictures are dropped in 5 of 5 runs. With `take`, closing stays ≤ 0.5 s, as Caza 2.3 measured. If a budget is not met, it is a blocker. Write down the 5 drop counts of `take` either way: they answer the 20 lost pictures of Caza 2.3.

#### 3.2 A take leaves a line in the log

**Files:** `luminifex-domain/src/recording.rs` (a pure function); `luminifex-core/src/replay_service/recording.rs` (`collect_outcomes`); `luminifex-platform/src/recorder/session.rs` (it fills `write_ms`).

- `SavedClip.write_ms` of a take is the time from the stop request to the closed file. Fill it in `rec_stop` and `rec_finish`, including closing in slices from 3.1. A recording that is not a take fills it too.
- `pub fn take_log_line(clip: &SavedClip, reason: EndReason) -> String`, in the style of `clip_log_line`: `take saved: 312.4 s, 1580 MB, 18744 pictures, closed in 2.1 s, camera yes, mic no, ended: stopped`. Never the path. `pub fn take_report(result, reason) -> (Level, String)`: a failure keeps today's line (`recording ended with an error: …`).
- `collect_outcomes` writes it once, for every outcome that does not `continue` (a take or a movie of the Studio; the word is `take` for both, with the kind as the last field: `kind: take|movie`).
- Check that `SavedClip.frames` and `bytes` of a take add up all its videos and parts. If they only count the last part, fix it in `ActiveTake::finish` and say so in State.

**New tests** (`recording.rs`, pure): `a_saved_take_says_how_long_how_big_and_how_it_closed`, `a_failed_take_says_why`, `a_take_line_never_says_where`.
**Tests that change:** none.

#### 3.3 The old badge goes away (P5)

**Files:** `luminifex-ui/src/rec.rs`; `apps/luminifex/src/shell/window.rs` (only the call); `i18n/strings.rs` (texts that are left unused).

- Delete `trouble_label` and the `trouble` argument of `draw`. The badge is drawn as it is today with `None`.
- Delete the texts only `trouble_label` used. First check that `arena/fault.rs` and `take_words.rs` do not use them.

**Tests that change:** deleted: `a_trouble_widens_the_badge_to_the_left_and_turns_it_amber`, `several_troubles_show_the_first_and_how_many_more`, and the trouble half of `the_badge_fits_the_smallest_window_in_both_languages` (the other half stays). `without_trouble_the_badge_is_the_same` is renamed `the_badge_is_drawn_as_before`, with the same checks. Any other test that breaks is a blocker.

#### 3.4 Every control of the Creator answers the keyboard

**Files:** `luminifex-ui/src/creator/tests.rs`, or a new `creator/keyboard_tests.rs` if it is cleaner.

- Test `every_creator_control_is_reachable_with_the_keyboard`, for four rooms: 1440×810, the half size of 2.2, 960×664, and full screen with the layer shown.
  - Press `F6` and go round with the arrow keys, collecting `ui.focus.focused_name()` until it repeats.
  - Compare against the names expected for each room, written in the test: the footer's buttons, the clip length's − and +, each tile's origin and button, full screen, and the monitor and exit in full screen.
  - With the microphone choice and a device list open, the same test covers their rows (`the_choice_answers_the_keyboard` already does it for the choice: reuse its helper).
- If a control is missing, give it focus as the others do (`ui.focus.state` and `take_press`) and say so in State.

**Tests that change:** none.

**PAUSA 1.** Sum up, then ask the author for:
- the answers to D1–D4;
- permission for the 🖥 tests of 3.1 and the probe (in series);
- a look at the gallery of 2.2.

Then stop.

### Block 4 — The author's acceptance session (👤)

Sonnet prepares it: a release build tagged locally `uso-<date>`, the gallery and `check_take.py`. The author runs it, and Sonnet writes the results in State. **Without the camera.** About an hour, with the game on the left monitor and Luminifex on the right half, as the author records. After each folder: `python tools\check_take.py "<folder>"`.

#### 4.1 Clips (PAUSA D of `CREATOR_PLAN.md`, Caza 0.3 and 3.1)

1. Play in the Creator without recording, with the replay at 3:00 and `clip.mp4` on. Save a clip of an unexpected moment with `Ctrl+Alt+S`. **Expected:** no stutter in the game; `check_take` OK; the files start together in an editor; `clip.mp4` plays on the phone.
2. Go to the Studio with a scene and the PC's sound (a video playing), go back to the Creator and save a clip at once. **Expected:** nothing from the Studio or the PC's sound in it (R14).
3. Save a clip in the Studio. **Expected:** the usual MP4.
4. Start a take in the Creator, save a clip during it, stop. **Expected:** both folders pass `check_take`; the take did not change.
5. Put the console to sleep for a minute and wake it. **Expected (Caza 2.1):** the replay keeps what came before, or says once that it started over. Write which.

#### 4.2 Takes and failures (PAUSA E)

1. A 5-minute take with the microphone on, in full screen. **Expected:** `check_take` OK, aligned at the end within 50 ms.
2. During a take in full screen, unplug the game's capture card USB and plug it back. **Expected:** the notice, the amber fault notice, then the notice that it is back and the normal colour. The take stays aligned at the end.
3. The same with the microphone.
4. Turn the microphone off and on by hand during a take. **Expected:** no fault notice.
5. Look at the fault notice in light and dark.
6. With **Record from the replay** on: a take stopped after 2 seconds. **Expected (3.1):** the game does not freeze, and the take begins with the replay.

#### 4.3 The voice (Dictifex 0.3, needs D4)

1. Set the microphone to **Dictifex**, record 1 minute talking (quiet for the first second). **Expected:** `audio-mic-limpio.wav` appears, `check_take` OK (24-bit mono), and it sounds cleaner and natural.

#### 4.4 What is pending to be seen

1. The gallery of 2.2, and the same screens live: the three tiles, the footer, the replay line, the microphone choice, the half-screen arrangement, and the Settings rows (`clip.mp4`, record from the replay, cleaning with Dictifex).
2. `F6` and arrows go through the Creator's controls.
3. Playing feels the same as in the Viewer.

#### 4.5 The long session (Caza 3.2, may run unattended)

1. Four hours in the Creator with the replay at 3:00, logging stats: `target\release\luminifex.exe --video UGREEN --log-stats measurements\creator-4h.csv --stats`.
2. Then `python tools\stats_summary.py creator-4h.csv 15 14400`, and the memory at the start and the end (Task Manager).

**Expected:**
- memory does not grow by more than 100 MB between hour 1 and hour 4;
- dropped pictures per second have a median of 0;
- latency p95 is within 1 ms of `0-2b`.

**PAUSA 2.** Sonnet writes everything in State. Each failure becomes either a task in block 5 or a blocker for the planner.

### Block 5 — Fixes from the session

Empty on purpose. Each failure of block 4 is written here by the planner as a task, in the format of block 3. If there is none, block 5 is ✅ with one line.

### Block 6 — With the M50 cable (👤, does not block 7)

This is the "With the M50 cable" list of `CREATOR_PLAN.md`, in order. Each folder goes through `check_take.py`.

1. The view and guides in light, dark and full screen.
2. A clap in front of the camera and the microphone: record 10 s and measure the delay in an editor. Set it, and check in another take that `toma.json` carries it negative.
3. 5 minutes aligned at the start and at the end. Repeat with a 120 fps source.
4. Turn the camera off and on during a take. **Expected:** it stays in time, with the fault notice while it is off.
5. Turn the M50 off **without** unplugging the capture card. Write down whether "No camera" appears, or whether the card keeps sending a picture (black or a sign). In the second case the planner decides.
6. C-6b and D-7: the measures with and without the camera, with the gate of `0-2b`.
7. A clip of an unexpected moment carries `camara.mp4`, aligned. One saved right after turning the camera on says so in `start_ms`.

### Block 7 — Closing

#### 7.1 Documents

- `CREATOR_PLAN.md`:
  - E-3 ✅ (pointing to blocks 1 and 3 here);
  - PAUSA D and PAUSA E done (with dates from block 4);
  - in State: "the Creator is finished" if block 6 is done, or "finished without the camera; block 6 waits for the cable" if not.
- `CAZA_PLAN.md`:
  - 3.1, 3.2 and its final pause, with the results of 4.1 and 4.5;
  - the known limit of 2.3 is closed by 3.1;
  - the memory budget as D1 decided.
- `DICTIFEX_PLAN.md`: 0.3 and its two blockers, as D2 and D3 decided.
- `ARENA_PLAN.md`: the keyboard test (3.4), and the part of §9 the session covered.
- `README.md`: the Creator section says nothing untrue after 3.1–3.3. For example: a take from the replay may take a few seconds to close.

**PAUSA FINAL.** Sum up in 5 lines. The Creator is finished when everything is ✅ except block 6, which closes when the cable arrives.

## Finished means

- `TAKE_CONTRACT.md` exists, and each rule names the code that makes it true. The three examples are read and written without losing anything.
- Stopping a take, whatever its kind, never freezes the replay. Each take leaves a line in the log.
- No dead code from the old badge. Every control of the Creator answers the keyboard, and a test keeps it so.
- The author has saved clips and takes in real use. Every folder passes `check_take.py`. A failure of the game, the microphone or the camera is seen in full screen and leaves the take aligned.
- Four hours in the Creator do not grow memory or lose pictures.

## Order

0.1 → 1.1 → 1.2 → 2.1 → 2.2 → 3.1 (🖥 pending) → 3.2 → 3.3 → 3.4 → **PAUSA 1** (D1–D4, 🖥) → 4.1–4.5 (👤) → **PAUSA 2** → 5 → 7.1 → **PAUSA FINAL**. Block 6 whenever the cable arrives.

## Risks

- **3.1 touches how every recording ends.** That is why `a_take_that_owes_nothing_closes_as_before` exists, and why the recorder's whole 🖥 set runs again in series at PAUSA 1, not only the new tests.
- **A Start queued while closing** could pile up if the user presses Record many times. Only the first `Start` is kept. Others are dropped as today (`RecCommand::Start(_) => {}`).
- **`check_take.py` judges the author's tests.** If it is wrong, a real failure passes. The fixtures `missing` and `misaligned` must fail, and the two real clips must give a result a person can check by hand.

## State

- 2026-12-13 (planner): plan written after the sweep. **Next: 0.1.**
