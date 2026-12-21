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
   Give the link to whoever asked, then [add the mockups](#add-mockups): they need the issue's number.

When the owner answers a question or changes their mind, edit the issue (`gh issue edit <n> --body-file …`): move the
answer to **Decisions** and update every section it affects, so the issue stays one consistent description.

## Add mockups

Every screen the issue changes gets a mockup of the **proposed** state, as a PNG image, never as ASCII art: in
Omnia's real style, rendered with the application's own components and the demo data. Each screen comes twice: the
desktop version in a browser window, then the mobile version in a phone, shown 300 px wide under it.

The host needs what [pull request evidence](pull-request-evidence.md#set-up-a-machine) needs (Node.js, Chromium for
the project's Playwright, and the GitHub CLI signed in with `gh auth login`), plus Python with Pillow
(`pip install pillow`). The images are uploaded to GitHub, like the ones dropped in GitHub's editor: nothing is
committed, and in a private repository only people with access to it can see them.

1. From the main checkout, create a worktree for the mockups (`ddev worktree add mockups-<n>`), fill it with the
   [demo data](dev-toolbar.md#demo-data) (`ddev laravel migrate:fresh --seed`), and save a signed-in session from it,
   on the host: `node .ddev/evidence-sign-in.mjs <its address>`.
2. Make the application show the proposed state with temporary changes under `resources/js/`: change an existing
   component, or render the new one with static sample data, in place of a page or a dialog. Vite reloads them at
   once. Never commit them: once the issue shows the images, discard them (`git restore resources/js`,
   `git clean -fd resources/js`), then remove the worktree and its branch from the main checkout
   (`ddev worktree remove mockups-<n>`, `git branch -D mockups-<n>`).
3. Take the raw screenshots on the host with Playwright, from the worktree, with a script under `.evidence/` (which Git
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

   Playwright hides the [dev toolbar](dev-toolbar.md)'s button by itself. A mockup of the toolbar itself starts at
   `?dev_toolbar=show`, then ends at `?dev_toolbar=hide`, or runs `.ddev/evidence-sign-in.mjs` again, since the choice
   stays in the session saved in `.evidence/auth.json` (see
   [Record a UI change](pull-request-evidence.md#record-a-ui-change)). A defect the issue isn't about, like an
   element that overflows the screen, may be hidden with a style injected by Playwright (`page.addStyleTag`): say so in
   the **Mockups** section.
4. Frame them into `.evidence/mockups/<n>/` with `.ddev/mockup-frame/frame.py`. It uses Playwright's headless Chromium
   (or the one `CHROME` names) and loads the application's font from the network. The desktop frame has the window's
   dots, a tab with the page's title (Omnia adds no suffix) and an address bar with its route on `omnia.test`; the
   mobile frame is a phone with a status bar. `--scale` overrides the scale of the raw screenshot (2 on desktop, 3 on
   mobile).

   ```sh
   python3 .ddev/mockup-frame/frame.py desktop .evidence/raw/collection.png .evidence/mockups/12/collection.png \
     --url omnia.test/ --title "My collection"
   python3 .ddev/mockup-frame/frame.py mobile .evidence/raw/collection-mobile.png .evidence/mockups/12/collection-mobile.png
   ```

   Name them after the screen, in kebab case: `<screen>.png` and `<screen>-mobile.png`.
5. Look at every image before using it: it shows what the issue says, legibly, without an error or a blank screen.
6. Save the issue's body next to them (`gh issue view <n> --json body -q .body > .evidence/mockups/<n>/body.md`) and
   write its **Mockups** section: one sentence on what they show, then for each screen a `####` heading, the desktop
   image at full width and the mobile one under it. Each image points at its file, relative to the body:

   ```markdown
   #### The collection, newest first
   ![Desktop. The page title with the Add an item to my collection button at its right, over three item cards](./collection.png)
   <img src="./collection-mobile.png" width="300" alt="Mobile. The same page on a phone, the cards one per row">
   ```

   The alternative text says what the screen shows, for whoever can't see the image.
7. Upload the images and update the issue, from the worktree. `.ddev/upload-mockups.py` uploads every image the body
   points at with `./` and prints the body with their GitHub addresses:

   ```sh
   .ddev/upload-mockups.py .evidence/mockups/12/body.md > .evidence/mockups/12/uploaded.md
   gh issue edit 12 --body-file .evidence/mockups/12/uploaded.md
   ```

   `gh issue edit --attach` uploads images too, but it leaves the `<img>` tags of the mobile images alone and adds a
   second copy of each at the end of the issue.

To change an image later, make it again with steps 1 to 5 in a new worktree, save the issue's body again, point that
image back at its new file (`./<screen>.png`), and run step 7: only the images that point at a file are uploaded. GitHub can't delete an uploaded image, so the old one
stays at its address, which the issue no longer shows.
