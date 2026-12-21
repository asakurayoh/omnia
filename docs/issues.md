# Open an issue

An idea or a bug becomes a GitHub issue that someone can implement without asking: what is wrong or missing, what
should happen, how to build it, and how to check it is done. Write the issue from the code, not from memory, and
open it directly with `gh issue create`; the owner reviews it on GitHub. When the change touches the interface, the
issue shows every screen it changes, as [mockups](#add-mockups).

## Write the issue

1. Read the code the idea touches, and any reference project it names, before writing: the issue names the files,
   components, routes and rules it changes, and builds on what exists.
2. Write it in English, with these sections as `###` headings, in this order:

   | Section | What it holds |
   | --- | --- |
   | **Context** | What exists today and why it falls short, with the files and the issues it builds on |
   | **Expected behavior** | What the user sees and can do once it's done, screen by screen, with the interface's labels |
   | **Mockups** | The screens it changes, when it touches the interface (see [below](#add-mockups)) |
   | **Proposed solution** | How to build it: data, routes, actions, components, docs and help to update. Suggest improvements the idea didn't ask for, marked as such |
   | **Acceptance criteria** | A checklist (`- [ ]`) a reviewer can tick, one fact per line |
   | **Open questions** | What the owner must decide; the section goes once every question is answered |
   | **Decisions** | The owner's answers, numbered, so the rest of the issue can refer to them |

3. Open it with a label, `enhancement` for something new or `bug` for something broken:
   `gh issue create --label enhancement --title "…" --body-file body.md`.
   Give the link to whoever asked. Add the mockups next, with `gh issue edit <n>`: their folder is named after the
   issue's number.

When the owner answers a question or changes their mind, edit the issue (`gh issue edit <n> --body-file …`): move the
answer to **Decisions** and update every section it affects, so the issue stays one consistent description.

## Add mockups

Every screen the issue changes gets a mockup of the **proposed** state, as a PNG image, never as ASCII art: in
Omnia's real style, rendered with the application's own components and the demo data. Each screen comes twice: the
desktop version in a browser window, then the mobile version in a phone, shown 300 px wide under it.

The host needs what [pull request evidence](pull-request-evidence.md#set-up-a-machine) needs (Node.js, and Chromium
for the project's Playwright), plus Python with Pillow (`pip install pillow`).

1. From the main checkout, create a worktree for the mockups (`ddev worktree add mockups-<n>`), fill it with the
   [demo data](dev-toolbar.md#demo-data) (`ddev laravel migrate:fresh --seed`), and save a signed-in session from it,
   on the host: `node .ddev/evidence-sign-in.mjs <its address>`.
2. Make the application show the proposed state with temporary changes under `resources/js/`: change an existing
   component, or render the new one with static sample data, in place of a page or a dialog. Vite reloads them at
   once. Never commit them: once the images are pushed, discard them (`git restore resources/js`,
   `git clean -fd resources/js`), then remove the worktree and its branch from the main checkout
   (`ddev worktree remove mockups-<n>`, `git branch -D mockups-<n>`).
3. Clone the orphan `issue-assets` branch, which is never merged, outside the checkout, or `git pull` an earlier clone:

   ```sh
   git clone --branch issue-assets --single-branch "$(git remote get-url origin)" /tmp/issue-assets
   ```

4. Take the raw screenshots on the host with Playwright, from the worktree, with a script under `.evidence/` (which Git
   ignores): desktop in a window 1100 px wide at device scale 2, mobile 390 px wide at device scale 3. Open the dialog,
   menu or error state the screen shows before taking it, and keep the useful height.

   ```js
   // .evidence/mockups.mjs, run with: node .evidence/mockups.mjs
   import { chromium } from 'playwright';

   const url = 'https://omnia-mockups-12.ddev.site';
   const browser = await chromium.launch();
   for (const [suffix, options] of [
       ['', { viewport: { width: 1100, height: 900 }, deviceScaleFactor: 2 }],
       ['-mobile', { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true }],
   ]) {
       const context = await browser.newContext({ ...options, storageState: '.evidence/auth.json', ignoreHTTPSErrors: true });
       const page = await context.newPage();
       await page.goto(`${url}/`);
       await page.waitForLoadState('networkidle');
       await page.waitForTimeout(800); // the font
       await page.screenshot({ path: `.evidence/raw/collection${suffix}.png` });
   }
   await browser.close();
   ```

   Hide the dev toolbar's button with a style injected by Playwright (`page.addStyleTag`) when it covers the screen.
   A defect the issue isn't about, like a header too wide for a phone, may be hidden the same way: say so in the
   **Mockups** section.
5. Frame them into the clone with `.ddev/mockup-frame/frame.py`. It uses Playwright's headless Chromium (or the one
   `CHROME` names) and loads the application's font from the network. The desktop frame has the window's dots, a tab
   with the page's title (Omnia adds no suffix) and an address bar with its route on `omnia.test`; the mobile frame is
   a phone with a status bar. `--scale` overrides the scale of the raw screenshot (2 on desktop, 3 on mobile).

   ```sh
   python3 .ddev/mockup-frame/frame.py desktop .evidence/raw/collection.png /tmp/issue-assets/issues/12/collection.png \
     --url omnia.test/ --title "My collection"
   python3 .ddev/mockup-frame/frame.py mobile .evidence/raw/collection-mobile.png /tmp/issue-assets/issues/12/collection-mobile.png
   ```

   Name them after the screen, in kebab case: `<screen>.png` and `<screen>-mobile.png`, under `issues/<n>/`.
6. Look at every image before using it: it shows what the issue says, legibly, without an error or a blank screen.
7. Commit and push them from the clone: `git add issues/<n>`, `git commit -m "docs(issue-<n>): <what they show>"`,
   `git push`.
8. Add them to the issue's **Mockups** section: one sentence on what they show, then for each screen a `####` heading,
   the desktop image at full width and the mobile one under it. The image addresses point at the branch on GitHub,
   here Omnia's (`https://github.com/asakurayoh/omnia/blob/issue-assets/…`):

   ```markdown
   #### The collection, newest first
   ![Desktop. The page title with the Add an item to my collection button at its right, over three item cards](https://github.com/asakurayoh/omnia/blob/issue-assets/issues/12/collection.png?raw=true&v=1)
   <img src="https://github.com/asakurayoh/omnia/blob/issue-assets/issues/12/collection-mobile.png?raw=true&v=1" width="300" alt="Mobile. The same page on a phone, the cards one per row">
   ```

   The alternative text says what the screen shows, for whoever can't see the image. When an image changes, push it
   under the same name and raise `v` in the issue, so GitHub shows the new one.
