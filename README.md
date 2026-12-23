<p align="center">
  <img src="docs/banner.png" alt="Orbit: a calm study tracker with a pixel night sky" width="100%">
</p>

<p align="center">
  <a href="https://george-coroi.github.io/study-log/"><b>Open Orbit</b></a>
  &nbsp;/&nbsp; Free &nbsp;/&nbsp; No install &nbsp;/&nbsp; No build step
</p>

<p align="center">
  <img src="docs/demo.gif" alt="A short clip from the Orbit launch video" width="70%">
</p>

<p align="center">
  <img src="docs/screenshot.png" alt="The Study tab at night: a Pomodoro ring, the moon blob on the left, and the bonsai on the right" width="90%">
</p>

Orbit is a study tracker for GCSE students, built by a GCSE student. It is written in Rust and runs in the browser as WebAssembly, with no install. Built with Claude (Anthropic).

If it helps your revision, a star on this page helps other students find it.

## What it does

| Tab | What you get |
| --- | --- |
| **Study** | Pomodoro, timer and stopwatch. Every session has a subject and an activity. |
| **Tasks** | Separate school and personal to-do lists. |
| **Topics** | Topic lists with a confidence rating and last-revised date for each, plus revision reminders. Science follows OCR Gateway A. Maths (1MA1) is laid out term by term from Year 9 to 11, with CGP revision guide page numbers. Maths, Further Maths (7M20), Computer Science (1CP2), French (1FR1) and Italian (1IN0) follow the Pearson Edexcel specifications. History (8145) and Design and Technology (8552) follow AQA. You can edit any list. |
| **Plan** | A weekly revision timetable. Tell it when you are free and it builds one for you, giving more blocks to the subjects you are least confident in and a weak or overdue topic to each block. Click a block to move it, tick it off or start the timer, or click an empty space to add one. Print it on one A4 page, add it to your phone's calendar as weekly events with reminders, and see the next block under Up next. There is also a list view and spaced-repetition suggestions. |
| **Habits** | Daily habits and a five-week heat map. |
| **Cards** | Flashcards in decks: import a text file, then Learn, Flashcards, Test or Match. Cards come back on a schedule, spread to finish before an exam date. |
| **Progress** | Study time (the week chart and the session log) and grades (a tab for each subject, with target grades). |

Study streaks count a day once you reach 30 minutes. There are four colour themes, and `?` shows the keyboard shortcuts.

## The pixel night sky

The look is a small pixel world that follows the clock and your progress.

- **Orbit, the moon blob** lives in the left sidebar. It hops by day and sleeps at night.
- **It studies with you.** While a focus timer runs it uses a prop for the subject: a scroll for History, a microscope for Biology, a flask for Chemistry, an atom for Physics, and more.
- **Outfits unlock with your total hours:** a sprout at 5, a cap at 20, a scarf at 50, a crown at 100.
- **The right-hand bar** has an aquarium that gains a fish for each session, a bonsai that fills out as you near your daily goal, a topic garden, and focus sounds (white, rain, brown, fire).

Add these to the web address to preview: `?hour=22` (time of day), `?study=biology` (a prop), `?outfit=100` (an outfit).

## Other looks

Settings > Look swaps the pixel world for a calmer style: Minimal (quiet and plain) or Swiss.

- **Swiss** is Apple's Liquid Glass on a vivid grainy gradient: lime, a deep forest-green band and hot fuchsia by default (butter, raspberry and eggplant in Ember, an orange sunset horizon in Sunset). The sidebar floats as glass (a floating tab bar on phones), the ground carries a film grain and the panels are smooth, clear glass that keeps the colour behind it, and the timer's controls are clear glass. Rims catch the light at the top left and bottom right and from the mouse, and in Chrome and Edge each pane's curved edge bends the gradient behind it. Type, controls and tick boxes follow Apple's own (SF Pro on Apple devices, Inter elsewhere). The Start button leans toward the mouse and fills with lime like a progress bar while a session runs.

## Accounts and privacy

Without signing in, everything stays in your own browser. Sign in with Google to keep your log on every device.

- One record per person, holding only their study data. Nothing else is read from your Google account.
- Security rules (`firestore.rules`) mean you can only read, save and delete your own record.
- Signing out clears the data from that device (it stays in your account), so shared computers stay private.
- Settings > Account > Delete my account data removes your saved log from your account and from that device.
- The page uses a Content-Security-Policy that blocks inline scripts, and the app never turns typed text into code.
- If you run your own copy and collect people's Google accounts, you are responsible for looking after them. For under-18s in the UK that means UK GDPR and the ICO Children's Code. Add a short privacy notice. Republish `firestore.rules` whenever it changes, or account deletion will be refused.

## Run your own copy

1. **Host the files.** Put this folder in a public GitHub repository, then Settings > Pages > Deploy from branch `main`, folder `/ (root)`.
2. **Make a Firebase project** (free Spark plan) at console.firebase.google.com.
   - Build > Authentication > Get started > Sign-in method > turn on **Google**.
   - Authentication > Settings > Authorised domains > add `YOURNAME.github.io`.
   - Build > Firestore Database > Create database (production mode), then Rules > paste in `firestore.rules` > Publish.
   - Project settings > General > Your apps > Web (`</>`) > copy the config.
3. **Paste the config** into `firebase-config.js` and commit.

The Google button then appears in Settings > Account. Accounts do not work when you open `index.html` straight from your computer (Google blocks that), so use the hosted address.

## Files

| File | What it is |
| --- | --- |
| `index.html` | the page |
| `boot.js` | starts the Rust build, or shows a note where WebAssembly cannot run |
| `rust/` | the whole app, in Rust, with its animations and cloud sync; `rust/build.sh` rebuilds `wasm/` |
| `wasm/` | the built app, committed because GitHub Pages has no build step |
| `styles/` | colours, spacing and layout |
| `sprites.js`, `ascii-animals.html` | the animals that roam behind the Pixel look |
| `firebase-config.js` | your Firebase settings |
| `firestore.rules` | who can read and write what |
| `docs/` | the images on this page |

## Known limits

- The last change wins if you edit on two devices at once. A tab checks for newer data when you switch back to it.
- Each person's record is limited to about 900 KB (many thousands of sessions).
- The timer is not synced between devices, only your data.
- There is no backup button yet.
