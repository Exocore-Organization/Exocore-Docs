<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Guide](README.md#guide)　 /　 [Screenshots](gallery.md)

# Media and audio

The **Tala** sample is silent. Record a few handclaps to practice cutting to a beat. The screenshots use a separate recording named **Bilang.mp3**.

## Add a photo, video or GIF

1. Move the playhead to the first frame where the image should appear.
2. Choose **+ Add → Media → Files**. On mobile, start with **+**. Select your file or use **View All** to browse media already in the session.
3. Drag the handles on the canvas to resize the layer. Use the pad in **Move & Transform** to position it.
4. Drag the ends of the clip to trim it. For a looping GIF, extend the right edge beyond one cycle and play through the join.

| [Desktop ↗](images/desktop/add-media.webp) | [Mobile ↗](images/mobile/add-media.webp) |
| :---: | :---: |
| [<img src="images/desktop/add-media.webp" width="640" alt="Desktop · Add a file at the playhead from the Media tab.">](images/desktop/add-media.webp) | [<img src="images/mobile/add-media.webp" width="188" alt="Mobile · Add a file at the playhead from the Media tab.">](images/mobile/add-media.webp) |

*Add a file at the playhead from the Media tab.*

If import fails, try a short H.264 MP4 under 20 MiB. If the error mentions decoded audio memory, shorten the recording. A compressed file can take much more memory during playback.

For an installed resource pack, select a sequence of PNG poses with **Make your own GIF**. Use Loop or Play Once to control its playback. See [Sprite animation and worlds](sprites.md) for both native frame-selection workflows and separate world-scroll speed.

## Add music or extract audio

- For a separate recording, go to the start and choose **Audio → Files**. Pick an MP3 or an M4A with AAC audio.
- For sound from a video, select the video layer and choose **⋯ → Extract Audio**. A compatible AAC track appears on a separate row in sync with the video. The video’s own sound is muted. A silent video needs a separate recording.
- Play the audio and tap the timecode at each clap. Pause, find the peak in the waveform and [snap a cut to the marker](timeline.md).

| [Desktop ↗](images/desktop/add-audio.webp) | [Mobile ↗](images/mobile/add-audio.webp) |
| :---: | :---: |
| [<img src="images/desktop/add-audio.webp" width="640" alt="Desktop · Use Files to choose your own recording.">](images/desktop/add-audio.webp) | [<img src="images/mobile/add-audio.webp" width="188" alt="Mobile · Use Files to choose your own recording.">](images/mobile/add-audio.webp) |

*Use Files to choose your own recording.*

## Generate voice-over and style word-timed captions

In the current release, **Add → Audio → ElevenLabs Voice-over** opens the full-screen voice workspace and can create an online voice clip using an explicitly selected saved profile. [Configure ElevenLabs](elevenlabs.md) first, then choose a real supported voice/model and generation language. Audio is saved in Media and inserted at the chosen playhead position. No account is needed for ordinary local audio editing.

For word-timed subtitles, add an editable text layer, open Caption styling (CC on mobile), set an outline and active-word color, and edit the timeline cue times. The caption remains a normal text layer, with no opaque backing bar by default. Use draft even timing as a starting point, then adjust to the actual speech. Draft timing is not automatic transcription or speech alignment. Up to 128 ordered nonoverlapping cues are supported per phrase; divide longer dialogue across layers. See the [native text/MCP contract](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.7/mcp/skills/text.md).

## Fade the sound in and out

| [Desktop ↗](images/desktop/audio.webp) | [Mobile ↗](images/mobile/audio.webp) |
| :---: | :---: |
| [<img src="images/desktop/audio.webp" width="640" alt="Desktop · Select the speaker to open Audio Volume. Use Mute to compare the mix.">](images/desktop/audio.webp) | [<img src="images/mobile/audio.webp" width="188" alt="Mobile · Select the speaker to open Audio Volume. Use Mute to compare the mix.">](images/mobile/audio.webp) |

*Select the speaker to open Audio Volume. Use Mute to compare the mix.*

Set the volume to **0%** on the first frame and tap the diamond. Advance **15 frames** and raise it to **80%**. Look for a second diamond. At 30 fps the fade takes half a second.

For a fade out, place a key at the current volume just before the end, then lower the volume to 0% on the last audible frame. To lower music during speech, place two keys before the line and two after it. Lower just the two inner keys.

## Change clip speed

| [Desktop ↗](images/desktop/speed.webp) | [Mobile ↗](images/mobile/speed.webp) |
| :---: | :---: |
| [<img src="images/desktop/speed.webp" width="640" alt="Desktop · In Time Remapping, 1.00x plays at the original speed.">](images/desktop/speed.webp) | [<img src="images/mobile/speed.webp" width="188" alt="Mobile · In Time Remapping, 1.00x plays at the original speed.">](images/mobile/speed.webp) |

*In Time Remapping, 1.00x plays at the original speed.*

Open the speedometer. Try **0.50x** for slow motion or **2.00x** to double the speed. Play through the next cut and realign the last beat if needed. Choose **Reset 1.00x** to restore normal speed. For animated speed, open the [curve](animation.md) between two speed keys.

---

← [Home and projects](projects.md)　 ·　 [Home](README.md)　 ·　 [Text, drawing and color](drawing.md) →
