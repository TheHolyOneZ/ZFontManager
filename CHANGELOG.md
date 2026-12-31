# Changelog

All notable changes to ZFontManager are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/).

## [0.21.4] — 2027-01-01

You can choose which file a preview shows, and the Intel Mac download is back.

### Added

- **Choose the file for the preview.** When several files hold the same font
  with different content, the details panel has a Use for preview button on
  each one. The cards, the style list, Compare, the waterfall and Edit with…
  then use that file. It doesn't change which file is switched on, and it is
  remembered. (#63)

### Changed

- The Intel Mac download is back. Intel Macs can update from 0.21.2 straight
  to this version.
- The README explains how fonts reach PhotoCraft, VectorCraft and DesignCraft.
  Their current versions pick up a font you switch on without a restart. (#19)

## [0.21.3] — 2026-12-29

Cleaning up duplicate font files is safer and shows what really is a copy.

### Added

- **Delete exact duplicates.** The details panel compares files that claim the
  same font and shows their size and SHA-256. Identical copies are marked
  Exact duplicate and have a Delete button. It shows which file moves to the
  Trash and which one stays, checks both again right before, and stops if one
  of them changed. System fonts stay protected. (#62)

### Fixed

- **One file under several names is no longer a name conflict.** Symlinks, hard
  links and linked font folders are recognized as the same file. They are
  listed together, without a warning and without a delete button. (#62)

### Changed

- There is no Intel Mac download for this version, because GitHub had no
  machine free to build it. On an Intel Mac, stay on 0.21.2. The Apple Silicon
  version does not run there.

## [0.21.2] — 2026-12-24

### Added

- **Sort by date.** The sort menu has Newest first and Oldest first, so the
  fonts you installed last are easy to find. The date also shows in the
  details panel, and when you hover over a font while sorting by date. It is
  the date the font file was created on your computer, so treat it as an
  estimate. Contributed by triplenick. (#61)

### Fixed

- **Exporting into a watched folder no longer piles up copies.** Export
  collection to folders… could be pointed at a folder ZFontManager already
  scans. The copies then counted as part of the collection, and every further
  export added all of them again. ZFontManager now asks before it exports into
  such a folder, and exporting again adds nothing that is already there. (#60)
- **A slow scan can be stopped.** Removing a watched folder while it is still
  being read stops the scan at once and starts over without it. Before, the
  scan ran to the end and the change was not picked up. You can also add
  another folder while a scan is running. (#60)
- The window opens right away and shows the scan progress. Until now it stayed
  hidden until the first scan was done, which could take minutes with a very
  large watched folder. (#60)
- **Exporting a font into the folder it is already in no longer empties the
  file.** Export family, Export font file and exporting a selection could
  overwrite the original with an empty file. They also no longer replace a
  different font with the same file name, the new one gets a number instead.
- **Fonts in a custom library folder show up again.** With Settings → Library
  folder set to your own folder, the fonts in it were missing from the library
  after a restart, and on Linux and macOS other apps couldn't use them.
- Restoring a font from the Trash no longer replaces a file that has taken its
  old place. Both are kept.
- Deleting a font on another drive no longer leaves a second copy in the
  system trash, and trash folders inside a watched folder are skipped.
- Fonts added while a scan is running are picked up afterwards.

## [0.21.1] — 2026-12-11

### Changed

- **Google Fonts ZIPs install the variable font only.** A ZIP from Google
  Fonts holds the variable font and also the same family as one file per style
  in a `static` folder. ZFontManager now installs only the variable font and
  leaves out the static styles it already covers, so your apps don't list
  every style twice. A note tells you how many were left out, and styles the
  variable font can't draw are still installed. Some apps only use the default
  style of a variable font, Blender 5.3 for example. If you need other weights
  there, turn off Settings → Library → Variable font only to get the static
  styles too. (#59)

### Fixed

- **Fonts from a ZIP stay installed when you drop them on Add to library.**
  They were unpacked into a temporary folder that was cleared right after, so
  the library pointed at files that were gone and the family disappeared at
  the next start. Fonts from a ZIP now always go into your library folder.
- With a library folder on another drive, the temporary copies from ZIPs and
  from the online browser were moved to the system trash after installing.
  They are deleted now instead.

## [0.21.0] — 2026-12-04

### Added

- **Edit with FontForge, or with any font editor you like.** Right-click a
  family and choose Edit with FontForge to open its upright regular style
  there. ZFontManager finds FontForge by itself when it is installed: the
  normal installer on Windows, FontForge.app on macOS, and the `fontforge`
  command or the Flatpak on Linux. Other editors can be added under Settings →
  Online and apps → Font editors with Add program…, and each one gets its own
  Edit with entry in the menu. You can rename them and give them extra
  arguments, with `{file}` where the font file should go. (#58)

## [0.20.0] — 2026-11-30

### Added

- **Open in ZFontStudio.** [ZFontStudio](https://zsync.eu/zfontstudio/) is the
  new font editor that goes with ZFontManager, free and
  [open source](https://github.com/TheHolyOneZ/ZFontStudio) like it. Right-click
  a family and choose Open in ZFontStudio, or click the pen-and-ruler button
  next to the star in the details panel. The upright regular style opens in
  ZFontStudio, which starts if it isn't running yet. If ZFontStudio isn't
  installed, the button opens its download page instead. About links to it
  too.
- **Test fonts straight from ZFontStudio.** Test in ZFontManager, in
  ZFontStudio, installs the font you are working on so you can try it in any
  app right away. It shows up in your library while the test runs. It is
  removed when you end the test or close either app, and at the next start if
  something crashed. Show in ZFontManager brings this window forward with
  that family selected.
- The two apps talk over a private connection on your computer that only
  they can use. Nothing goes over the network, and the Privacy section of the
  README lists it.

## [0.19.1] — 2026-11-27

### Added

- **Mac-style window buttons on macOS.** The close, minimize and zoom buttons
  now sit on the left as traffic lights, where Mac users expect them, instead
  of the Windows-style buttons on the right. Contributed by amasun. (#56)
- **Pinch to zoom on macOS.** A trackpad pinch, ⌘ + scroll and ⌘ + / − / 0 now
  resize the previews reliably. Contributed by amasun. (#56)
- **⌘ ⌫ moves fonts to the trash on macOS**, as in Finder, and Ctrl +
  Backspace does the same on Windows and Linux. The shortcuts sheet shows ⌘
  and ⇧ on a Mac. Contributed by amasun. (#56)

### Changed

- **The whole Google Fonts catalogue is browsable.** The online browser used to
  show the first 400 results and ask you to narrow the search down. It now
  lists every family and only draws the rows on screen, so scrolling and
  resizing stay smooth. The Nerd Fonts list works the same way. Contributed by
  amasun. (#57)

### Fixed

- **Shortcuts no longer act on the library behind the command palette.** With
  the palette open, Space, the arrow keys, C, F, Delete, / and Esc used to
  reach the font list underneath. Contributed by amasun. (#56)
- **Ctrl + K works with Caps Lock on**, and Ctrl + plus, minus and 0 also work
  on keyboard layouts that put those keys elsewhere. Contributed by amasun.
  (#56)

## [0.19.0] — 2026-11-27

### Added

- **Themes you can make your own.** Settings → Appearance now has eight
  themes: Ink, Graphite, Darkroom and Blueprint for dark, Paper, Letterpress,
  Riso and Process for light. Pick one of each, and System switches between
  them along with your desktop. The simple editor changes the accent color,
  the corners (square to round) and the font the app itself is set in. The
  advanced editor gives every color its own picker: window, toolbar, sidebar,
  cards, inspector and menus, fields, borders, text, font previews, switches
  (on, off and the knob), the size slider, scrollbars, the selection and focus
  outlines, status colors and the format badges. A theme can be copied as
  JSON, exported to a file and imported again.
- **Any font in your library can be the interface font.** Pick it under
  Appearance, or right-click a font and choose **Use as interface font**. The
  font previews keep their own fonts.
- **A sidebar you can resize and rearrange.** Drag the line between the sidebar
  and the font list to make it wider or narrower, and double-click it to reset.
  Drag the rows under Browse, or the Collections, Tags and Watched folders
  headings, to change their order. Right-click a row to hide it. Settings →
  Sidebar lists every item with drag handles and eye toggles, so you can bring
  hidden ones back or reorder them there.
- **Search inside the filter menu.** The filter menu opens with a search field
  that already has the focus, so you can type "cyril" or "mono" instead of
  scrolling. <kbd>↑</kbd> <kbd>↓</kbd> move through what's left and
  <kbd>Enter</kbd> switches a filter on or off. <kbd>Esc</kbd> clears the
  search first, then closes the menu. **Clear all** turns every active filter
  off.
- Two new command palette entries: **Change theme and colors** and
  **Customize sidebar**.

### Changed

- **A bigger Settings window.** Settings now opens as a large window with its
  pages listed on the left (General, Library, Appearance, Sidebar, Online and
  apps, Data, About) and a search field that finds any setting on any page.
  <kbd>Ctrl</kbd> <kbd>F</kbd> (<kbd>⌘</kbd> <kbd>F</kbd> on macOS) jumps to it.
- **A new tag window.** Tagging several fonts at once now starts in a real
  search field: type to narrow your tags down, use <kbd>↑</kbd> <kbd>↓</kbd>
  and <kbd>Enter</kbd> to pick one, or press <kbd>Enter</kbd> on a new name to
  create it. Tags are plain labels with a check box instead of colored bubbles,
  and show a dash and a count when only some of the selected fonts have them.
- **A tour that covers the whole window.** The tour now has 22 steps in six
  chapters and puts the spotlight on the exact control it describes: filters,
  sorting, the on/off switch, selecting, the bulk actions bar, compare,
  collections, tags, the command palette, and the new sidebar and theme
  options. Each step shows its keyboard shortcut and how far along you are.
- **A calmer look.** The purple gradients, glows and glowing rings around
  input fields are gone. Switches, buttons and badges use one flat accent
  color, fields show focus with a brighter border, the selected sidebar row is
  a plain highlight, and the small all-caps headings are now in sentence case.
  Every button and panel is still where it was.

### Fixed

- **Text in the tag window's field sat out of line.** The field borrowed its
  height from the toolbar, which it isn't part of, so the text and its outline
  didn't line up.
- The tag window said "Tag 1 fonts" for a single font. It now says
  "Tag 1 font", in every language.

## [0.18.1] — 2026-11-26

### Added

- **Drop font folders straight into a collection.** While you drag fonts,
  folders or ZIP archives over the window, the drop screen now also lists your
  collections. Drop on one and the fonts are added to the library and to that
  collection in one go, including fonts that were already in your library.
  Drop on **New collection** to create one named after the folder; the name
  can be changed before you confirm it.

### Fixed

- **A font with many styles couldn't be collapsed again.** Pressing on a card
  made the whole card shrink slightly as a click effect. On a card with 72
  styles open, that moved its top by about 40 pixels, so the styles button
  slid away from under the mouse and the click selected the card instead of
  closing the list. Cards no longer shrink when pressed. Selecting a very tall
  card also no longer jumps the view to its bottom end.

  Reported by teherauto. (#55)

- **Cards in the grid weren't lined up on the left.** Switched-off fonts were
  drawn one percent smaller than active ones, so in a large library with both
  kinds mixed, the left edges of the cards zig-zagged. All cards are now the
  same size.

## [0.18.0] — 2026-11-25

### Added

- **Reset the preview text in one click.** As soon as the preview text differs
  from the default sentence, a small ↺ button appears in the field, next to
  **AA**. Clicking it brings back the default sentence for your language.

  Suggested by sort0m. (#54)

- **See a font's collections on its card.** Cards in the grid now show the
  collections a family belongs to as small labels next to the star: the first
  two by name, and "+2" and so on for the rest, with their names when you hover
  over it. Click a name to open that collection. Fonts that aren't in any
  collection look exactly as before.

  Suggested by ghostgabriel. (#53)

### Fixed

- **The bottom of a long right-click menu was out of reach.** With many
  collections, the menu for a font gets taller than the window. It measured
  its own height while its opening animation still had it slightly shrunk, so
  it was placed a little too low and its last entries ended up below the edge
  of the window; and scrolling with the mouse wheel closed the menu instead of
  scrolling it. The menu now always fits inside the window, and you can scroll
  through it with the wheel.

  Reported by ghostgabriel. (#53)

## [0.17.0] — 2026-11-18

### Added

- **Keep your folder structure when you import a folder.** When you drop a
  folder that has subfolders, the "fonts added" message now offers **Make
  collections from its folders**. Each first-level subfolder becomes a
  collection with everything inside it, so a library sorted into `Sans Serif`,
  `Serif` and `Display` keeps that order in the sidebar. A folder without
  subfolders becomes one collection with its own name. This works whether you
  add the fonts where they are or copy them into your library folder, and
  fonts that were already in your library count too. If a collection with the
  same name exists, the fonts are added to it.

  Suggested by Ringomaro. (#52)

### Fixed

- **A font in two files no longer looks like a problem when it isn't one.**
  Having the same font as both `.ttf` and `.otf` made the detail panel warn
  that apps "may pick either one unpredictably", even when only one copy was
  switched on, or none. That only happens when two or more copies are active
  at the same time. Now the warning appears only then; otherwise the panel
  calmly says that the same font is in several files and that other apps
  aren't affected, and you can still remove the copy you don't need. The small
  badge on the card says the same.

  Reported by Jadooooooooo. (#51)

## [0.16.0] — 2026-11-16

### Added

- **Hungarian.** ZFontManager now speaks Magyar, complete with every text in
  the app. It's picked automatically when your system is set to Hungarian, and
  you can choose it any time under **Settings → Language** or from the command
  palette.

  Translated by teherauto. (#50)

### Fixed

- **Fonts switched off on Windows still showed up in Inkscape and Krita.**
  These apps find fonts through fontconfig, and since 0.13.0 ZFontManager keeps
  a rules file for them that hides the fonts you've switched off. On Windows,
  though, fontconfig writes a font's path with a forward slash for the folder
  and a backslash before the file name, so it never matched the rules, and the
  fonts stayed visible. Fonts from a watched folder were affected the same way:
  the ones you had switched on showed up, but so did the ones you hadn't. The
  rules now match a path whichever slash it uses. Checked against fontconfig's
  own matching code with the exact rules file sort0m sent: the switched-off
  font is hidden, and the fonts around it aren't. Restart Inkscape or Krita
  once after updating.

  Reported by sort0m. (#46)

- **Longer languages no longer cut off the top bar.** The buttons in the top
  bar switched to their compact, icon-only form at a fixed window width that
  was tuned for English. In languages with longer words, like Hungarian or
  German, the labels could push the last buttons out of view first. The bar
  now checks whether everything actually fits and switches to the compact form
  as soon as it doesn't.
- **Long labels in the detail panel overlapped their values.** Labels such as
  "Írásrendszerek" (Scripts) were wider than their fixed column and ran into
  the text next to them. The label column now grows to fit the longest label.
- **Shortened sidebar entries show their full name.** Hovering over an entry
  in the sidebar that is cut off with "…" now shows the whole text.

## [0.15.1] — 2026-11-13

### Fixed

- **A huge fontconfig file slowed down Linux with large libraries.** Every font
  you switched off got four lines of its own in the fontconfig file, and the
  whole file was also copied into the settings of every Flatpak app. With a few
  thousand fonts switched off that came to several megabytes, and every app had
  to check each of its fonts against every line whenever it started or noticed
  the file had changed, which made switching a font slow and the whole desktop
  sluggish. The file is now built per folder: when most fonts in a folder are
  off, it hides the folder in one line and lists only the fonts that stay on.
  Fonts LibreOffice bundles are only mentioned when LibreOffice really has
  them, Flatpak apps get only the paths they can see, and the file is only
  rewritten when something actually changed. Switching a font on or off no
  longer rebuilds the system's font cache either, since that's only needed when
  font files are added. A library of 3,000 fonts with 200 switched on now takes
  about 200 short lines instead of 11,000 long ones, and it takes effect on the
  first start of 0.15.1. Checked against fontconfig itself: exactly the fonts
  that are switched on show up.

  Reported by MLteY. (#49)

## [0.15.0] — 2026-11-12

### Added

- **Previews in the Google Fonts list.** The cards in **Online → Google Fonts**
  used to show only a name, so you had to open a family to see what it looks
  like. Every card now shows your preview text in its own typeface, at the size
  you've set (up to a limit, so the cards stay readable). Only the cards you
  can see load a preview, a few at a time, and each one is a small Latin-only
  file of about 20 KB from Fontsource's CDN (`cdn.jsdelivr.net`), kept on your
  computer so it isn't downloaded twice. Families without Latin letters say
  "Open it for a preview" instead of showing your text in a fallback font. The
  full font is still only downloaded when you open or add a family. Nerd Fonts
  keep their preview on click, because they don't come in small preview files.
  `cdn.jsdelivr.net` is the one new address the online browser contacts, and
  it's listed under the setting along with the others.

  Suggested by zinzip. (#48)

## [0.14.0] — 2026-11-09

### Added

- **Ctrl + mouse wheel changes the preview size.** Hold Ctrl (or ⌘ on macOS)
  and scroll anywhere in the library to make the previews bigger or smaller,
  in the same steps as the size slider. Over the glyph grid in the detail panel
  it changes the glyph size instead. <kbd>Ctrl</kbd> <kbd>+</kbd> and
  <kbd>Ctrl</kbd> <kbd>−</kbd> do the same from the keyboard, and
  <kbd>Ctrl</kbd> <kbd>0</kbd> goes back to the default size.

  Suggested by sort0m. (#42)

- **Export a collection to folders.** Right-click a collection and choose
  **Export collection to folders…**. ZFontManager creates a folder named after
  the collection, with one subfolder per family, and copies the font files into
  it. Sort a messy font folder in the app first, export it, and you have a tidy
  one. The original files aren't touched. Exporting again into the same place
  skips files that are already there and never overwrites a different file
  with the same name.

  Suggested by ahcene-bouazza. (#45)

- **Turn watched folders into collections.** Right-click a watched folder in
  the sidebar to make a collection from it, to make one collection per
  subfolder (a folder per client becomes a collection per client), or to add
  all its fonts to a collection you already have. Doing it again later adds the
  fonts that have arrived since.

  Suggested by macos15. (#43)

### Fixed

- **Fonts in watched folders weren't really active on macOS and Linux.** The
  switch showed them as active, but the system was never told about them, so
  other apps, like ArtCraft's VectorCraft and DesignCraft, couldn't see them.
  On macOS, switching one off even moved the file out of your folder. Fonts in
  watched folders now work the way they already did on Windows: they start
  switched off, and switching one on puts a link to it in your personal font
  folder (`~/Library/Fonts` on macOS, `~/.local/share/fonts/ZFontManager` on
  Linux), where every app looks. Switching it off removes the link again. The
  font files themselves are never moved, renamed or copied, and two files with
  the same name in different folders get a link each. Fonts the old version had
  moved aside on macOS are put back into their folder on first start. Because
  they were never really active, all fonts in watched folders show as off after
  the update, so switch on the ones you need. Tested on Linux with fontconfig;
  macOS uses the same kind of link that **Add to library** already relies on.

  Reported by macos15. (#43)

## [0.13.0] — 2026-11-06

### Added

- **Portable version for Windows.** A new `ZFontManager_<version>_x64-portable.zip`
  runs without installing: unzip it anywhere, a USB drive included, and start
  `ZFontManager.exe`. Settings, tags, collections, covers, the trash and the
  app's own browser data are kept in a `data` folder next to it. The
  `portable.txt` file switches this on, and deleting it brings back the normal
  settings folder. The About page shows when portable mode is on, and clicking
  it opens the folder. Which fonts are active is still stored by Windows itself,
  because that's how Windows activates fonts. The portable version needs the
  Microsoft Edge WebView2 Runtime, which comes with Windows 11 and current
  Windows 10.

  Suggested by nv-lautaro. (#40)

### Fixed

- **Fonts activated in ZFontManager were missing in Krita on Windows.** Krita
  finds fonts through fontconfig, which doesn't read the Windows font registry
  and only looks in the Windows font folders. Fonts in a watched folder are
  activated right where they are, so Krita never saw them, and fonts
  deactivated in your library still showed up in it. ZFontManager now keeps a
  small fontconfig file in `%USERPROFILE%\.config\fontconfig\conf.d` up to date,
  so apps that find fonts this way see exactly the fonts that are active, and
  not the ones you've switched off. Checked against the font settings that
  Krita 6.0.4.1 ships with, and the rules themselves were tested with
  fontconfig: active fonts in watched folders and their subfolders show up,
  inactive ones next to them don't. Restart Krita after activating fonts.

  Reported by StudioXV. (#41)

## [0.12.0] — 2026-11-05

### Added

- **Uppercase previews.** A new **AA** button in the preview text field, also
  in the command palette, switches every preview to capitals, which makes
  display and headline typefaces easier to compare. The text you typed stays
  as it is, and the choice is remembered between sessions.

  Suggested by sort0m. (#37)

- **Tag a whole selection from the selection bar.** Tagging many fonts used to
  be tucked away in a menu. The selection bar now has its own **Add tags**
  button, and the dialog shows your existing tags as chips that tell you
  whether all, some or none of the selected fonts have them. Click a chip to
  apply or remove it, or type a new tag and keep going without reopening the
  dialog. Tagging a big selection now happens in one step instead of font by
  font.

  Suggested by pablogila. (#38)

### Changed

- **The format label names every format.** The label next to a family's name
  showed only one format, picked by whichever file was read first, so a family
  with both `.ttf` and `.woff` could be labelled just `WOFF`. It now lists them
  all (`TTF · WOFF`), with installable formats first, in the cards, the list,
  the detail panel and Compare. The format list in the detail panel uses the
  same order.

  Suggested by Jadooooooooo. (#36)

- **The details panel closes faster.** Closing it took about half a second
  because it used the same soft spring as opening. It now slides out in under
  0.2 s, so the font list gets its space back right away. Opening stays smooth.

  Suggested by sort0m. (#34)

### Fixed

- **Deactivated fonts stayed visible in Flatpak apps.** Flatpak apps see your
  fonts under different paths, and many can't read your personal font settings
  at all, so nothing ZFontManager deactivated ever reached them. Deactivating
  now covers them too: each Flatpak app gets the same list, written with the
  paths it actually sees, and apps you install later are picked up the next
  time ZFontManager starts. LibreOffice was hit twice, because the Flatpak and
  libreoffice.org builds also carry their own private copies of fonts like
  Noto. Those copies are now switched off along with yours. Checked against
  the real Flatpak LibreOffice: after deactivating Noto, its font list went
  from every Noto family to none, apart from the emoji font in the Flatpak
  runtime. Apps read the font list when they start, so one that's already open
  still needs a restart, and the notification now says so.

  Reported by pablogila. (#39)

- **Deactivating many fonts at once on Linux was slow.** Every single file
  rewrote the whole font list and started its own `fc-cache`, so a big family
  could freeze the app for a while. A selection of any size is now one write
  and one `fc-cache`: 636 files took 15 ms in testing.

- **"This format can't be previewed yet" on perfectly good fonts.** On Windows
  the preview engine is much stricter than Windows itself, and refuses many
  older fonts over details like a short `OS/2` table or an old `post` format.
  When a preview is refused, ZFontManager now rebuilds a clean copy of the font
  in memory just for the preview, without touching the file. If that isn't
  possible and the font is active, it asks the system for the font instead.
  The message for the rare font that still can't be shown no longer blames the
  format.

  Reported by Jadooooooooo. (#35)

- **Tall and decorative fonts were cut off in the preview.** Scripts and other
  fonts whose glyphs reach past their official line height lost their tops,
  bottoms and swashes. Previews now measure the real shape of the text and make
  room for it, in the cards, the style rows, the detail panel, the Waterfall
  view and Compare.

  Reported by Jadooooooooo. (#35)

- **Reduce Motion didn't make anything quicker.** The setting promised quick
  fades, but it only removed the sliding and kept every fade at full spring
  length, so closing the details panel still took almost half a second. With
  Reduce Motion on (or the system's reduced-motion setting), every spring
  animation in the app is now a 0.1 s fade: the details panel, Settings, the
  command palette, dialogs and toasts open and close almost instantly, and
  lists no longer cascade in one card at a time.

  Reported by sort0m. (#34)

## [0.11.1] — 2026-11-04

### Changed

- **No more duplicate preview in expanded cards.** When a family's styles are
  expanded, the family preview now folds away and the style rows take its
  place, so Regular no longer shows twice and expanded cards are shorter. The
  name, badges, star and switch stay visible, and collapsing the card brings
  the preview back. This works for single cards and for *Expand all styles*.
  Families with only one style no longer expand at all, so they never show the
  same preview twice.

  Suggested by sort0m. (#33)

### Platforms

- **No macOS build for this release.** The macOS installers are not part of
  0.11.1. On a Mac, 0.11.0 keeps working (the only change in 0.11.1 is how
  expanded cards look), or build 0.11.1 from source with `pnpm tauri build`.

## [0.11.0] — 2026-11-03

### Added

- **Select fonts with checkboxes.** Every font now has a checkbox: in the
  corner of a Grid card, as the first column of the List view, and on a Cards
  tile when you hover it. Ticking boxes builds a selection without opening the
  detail panel, and Shift-click selects a range. A new **Select all** button
  in the top bar (and a header checkbox in the List view) selects every font
  in the current view, whether that's the library, a collection, a tag, a
  watched folder or a search result. Click it again to clear the selection.

  Suggested by pablogila. (#31)

- **Selection bar with bulk actions.** With two or more fonts selected, the
  bar at the bottom now offers Activate, Deactivate, Favorite, Move to Trash
  and Compare, plus a ⋯ menu for collections, tags and export. Moving many
  fonts to the Trash now shows one notification with one Undo instead of one
  per font, and undoing a bulk activation puts every font back exactly as it
  was.

  Suggested by pablogila. (#31)

- **Glyph size slider.** The Glyphs section of the detail panel has its own
  size slider, from 16 px up to 96 px, and the grid reflows to fit. Double-click
  it to reset. The size is remembered between sessions.

  Suggested by sort0m. (#30)

### Fixed

- **Space only toggled the last selected font.** After <kbd>Ctrl</kbd>
  <kbd>A</kbd>, pressing Space activated or deactivated just one font. Space
  now works on the whole selection: if any selected font is on, it turns them
  all off; if all are off, it turns them all on. **F** now favorites the whole
  selection as well.

  Reported by pablogila. (#32)

- **Shortcuts stopped working after using a slider.** Dragging the preview
  size slider left it focused, and every shortcut (Escape, Space, Delete…)
  was ignored until you clicked somewhere else.

## [0.10.0] — 2026-11-02

### Added

- **Turn single styles on or off.** Every style in an expanded family card and
  in the detail panel's style list now has its own switch, so a twelve-style
  family can put just Regular and Bold into your design app's font menu. The
  family switch still turns every style on or off at once, and "Partly active
  · 2 of 12 styles" counts styles, not files.

  Suggested by Jadooooooooo. (#29)

- **Expand all styles.** A new button in the top bar (in the Grid view) and in
  the command palette opens every family card at once, so the whole library
  can be browsed and compared style by style. The choice is remembered between
  sessions, and single cards can still be opened or closed on their own.

  Suggested by sort0m and megavolkan. (#26, #27)

- **Watched folders in the sidebar.** Each folder you watch in Settings now has
  its own entry under *Watched folders*, with the number of families in it.
  Clicking one shows only the fonts from that folder, together with search,
  filters and sorting. Hovering shows the full path; right-click opens the
  folder in your file manager.

  Suggested by Jadooooooooo. (#25)

### Fixed

- **Different formats of one font showed up as separate styles, and the
  switch failed with WOFF files.** Web fonts (WOFF and WOFF2) were never
  actually read: they took their name from the file name and always counted as
  "Regular". So `Lato.ttf`, `Lato.woff` and `Lato.woff2` looked like three
  Regular styles, raised a name-conflict warning, and `Lato-Bold.woff2` ended
  up as a family of its own. Web fonts are now decoded and read like any other
  font, so each format joins the right family and style, and a style shows its
  formats as small badges (TTF · WOFF2 · WOFF) instead of repeating itself.
  Different formats of the same font no longer count as a name conflict.

  On Windows and macOS, which can't install web fonts as desktop fonts, a
  family that also had a WOFF in it looked "partly active" forever, and
  clicking its switch tried to install the WOFF and failed. WOFF and WOFF2 files
  are now listed with a *Web font* badge there, left out of the family's on/off
  state and never sent to the system, so the switch works on the TTF and OTF
  files. On Linux, where fontconfig loads web fonts, they keep a switch like any
  other font.

  Reported by Jadooooooooo. (#28)

- **A long file path in the detail panel overlapped the rows above it.** The
  Location row now wraps downward.

## [0.9.0] — 2026-10-28

### Added

- **Nerd Fonts in the online browser.** The Online section has a second tab
  that lists every font in the latest official
  [Nerd Fonts](https://www.nerdfonts.com/) release (72 families today,
  JetBrainsMono, Noto, FiraCode and Hack among them), with search, the
  original font each one is patched from, its licence and a live preview.
  Pick the variants you want — **Nerd Font**, **Mono** for terminals that
  need every icon in one cell, **Propo** for interfaces — and add the family
  with one click. The archive comes straight from the
  ryanoasis/nerd-fonts release and is checked against the SHA-256 checksum
  published with it before anything is installed. The licence files from the
  archive are saved with the font, and fonts whose original name is reserved
  show why Nerd Fonts renamed them (Source Code Pro becomes SauceCodePro).
  The preview shows the original font, so opening a family downloads one small
  file instead of the whole archive.

  Suggested by VortexFlickens. (#24)

- **Cover images and a Cards view.** Any family can now have a cover image —
  a specimen poster, a screenshot, anything that helps you recognise it. Set
  it from the right-click menu, the new Cover section in the detail panel, or
  the button on a tile. A cover shows as a thumbnail on the font's card in the
  Grid and List views and as a banner at the top of the detail panel, with
  buttons to change or remove it. The new **Cards** view in the top bar shows
  the library as a gallery of tiles with those covers; families without one
  show their name in their own typeface. Covers are copied into the app's data
  folder, so moving or deleting the original image doesn't lose them. PNG,
  JPEG, WebP, GIF and BMP files up to 25 MB are accepted, and the file's
  contents are checked, not just its extension.

  Suggested by Domi94sosa. (#23)

### Changed

- The online browser now also contacts `github.com` and
  `release-assets.githubusercontent.com`, for the Nerd Fonts releases. Both
  are listed under the toggle in Settings, still only when you open the Nerd
  Fonts tab or download, and redirects are only followed to these listed
  hosts.
- **The search and sample text fields no longer shrink to nothing.** With the
  detail panel open or in a small window, they used to be squeezed down to
  their icons. The top bar now adapts to its width: the Sort and Compare
  buttons drop their labels first, and when it gets tighter the two fields
  move onto their own full-width row above the other controls.
- The view buttons in the top bar have labels for screen readers and a
  tooltip.
- All nine languages have the new strings.

## [0.8.1] — 2026-10-26

### Fixed

- **Linux and macOS: a linked font was reported as a name conflict with
  itself.** A font added with **Add to library** stays where it is, and
  activating it puts a link to it in the library folder. The scan followed
  that link and found the font a second time, so the original and the link
  showed up as two files with the same name and every activated linked font
  got a conflict badge. A link that points at a linked font is now recognised
  as the same font and the library keeps one entry with the original path, so
  activating and deactivating work as before. A real second copy of a font is
  still reported.

  Reported by chinchah-lab, with the exact code path. (#21)

### Changed

- **Collections and tags can be picked several at a time.** Ticking a
  collection or tag in the right-click menu no longer closes it, so a font, or
  a selection of fonts, can go into several collections in one go. Each tick
  shows straight away; Esc or a click outside closes the menu. If saving a
  collection for a selection fails, the change is now undone and reported
  instead of failing silently.

  Suggested by emuspawn. (#20)

## [0.8.0] — 2026-10-23

### Fixed

- **Affinity only got one style of a family.** When a document used a font,
  the Affinity integration switched on that one file and nothing else, so a
  document set in Regular left the other eleven styles of a twelve-style family
  asleep and Affinity's font menu offered Regular alone. A matched font now
  wakes its whole family, the way Affinity lists it. Only styles that were off
  are switched on, so quitting Affinity no longer turns off styles you had
  activated yourself.

- **A family looked active when only one of its styles was.** The family switch
  was on as soon as any single style was active, which hid the problem above:
  there was no reason to click it. Families now have a third state. A partly
  active family shows a centred switch and "Partly active · 1 of 12 styles" in
  the detail panel, and one click activates the styles that are missing. It
  appears under both **Activated** and **Deactivated** in the sidebar.

- **Affinity font names with spaces in the family were never matched by
  family.** PostScript names drop the spaces ("SourceSerif4-Semibold"), and the
  fallback compared them against the spaced family name, so it found nothing.
  Names are now compared with spaces and hyphens ignored. A name that matches
  no family in the library is skipped instead of being guessed.

- **Windows: a font Windows refused to load still counted as active.** The
  result of loading the file was never checked, so a font could be registered,
  shown as active and still be missing from every other app. The file is now
  loaded first and only registered once that worked; if registering fails, it
  is unloaded again. Either way the toggle reports the error.

- **Turning on part of a batch reported only the first error.** Activating a
  family or a selection now says how many files failed ("3 of 12 fonts
  failed: ..."), and the library reloads its real state instead of flipping
  every switch back as if nothing had changed.

- **macOS: activating a font that was already active failed** with "no parked
  copy recorded", which would have broken activating the rest of a partly
  active family. It is now a no-op. A failed move back out of the parking
  folder also no longer forgets where the file was parked.

- **Activate until close could turn off styles that were already on.** It sent
  every file of the family, so closing the app deactivated styles you had
  switched on permanently. It now only sends the ones that were off.

Reported by zeusextremachine on Windows with Affinity by Canva, with an
unusually thorough investigation. (#18)

### Added

- **An activation log.** Every activation and deactivation is written to
  `activation.log` in the app data folder, with the result for each file and
  the names inside it (family, style, full and PostScript name). On Windows it
  also records how many fonts Windows loaded from the file and which registry
  entry was written. When a file claims the same name as one already
  activated, or shares its PostScript name with another file the library scan
  found (system fonts included), the log warns about it: apps then show only
  one of the two, which looks exactly like a missing style. Fonts Windows refuses to load at startup
  are logged too. The log stays under 1 MB.

### Changed

- All nine languages gained the string for partly active families.
- `pnpm test` runs tests for the Affinity matching and family states, and the
  Rust side has tests for the log.

## [0.7.2] — 2026-10-15

### Fixed

- **The Affinity connection status in Settings did not refresh while the panel
  was open.** It showed whatever it found the moment you opened Settings, so
  during the startup grace period added in 0.7.1 it could sit on
  "Offline · Affinity link failed..." long after Affinity had connected. That
  wording is identical to one of the errors from #16, which made a working
  installation look like a failed one. The panel now follows the link live.

- **Opening Settings could connect to Affinity during its startup.** The status
  check ran a full connection of its own, outside the grace period that keeps
  the watcher away from Affinity while it starts — so opening Settings at the
  wrong moment could trigger the very crash 0.7.1 fixes. The watcher now
  publishes what it already knows, and the panel reads that instead of opening
  a connection. The *Test connection* button still probes on demand, as before.

  Found while testing 0.7.1 on Windows.

## [0.7.1] — 2026-10-15

### Fixed

- **Affinity could be taken down at startup by the font activation
  integration.** Affinity's MCP server starts accepting connections before the
  application has finished initialising, and ZFontManager connected to it the
  instant the process appeared — often while Affinity was still on
  "Initializing...". The request landing in that window could close Affinity
  with no error dialog, and left ZFontManager showing
  "preamble read failed: error decoding response body" or a failed link to
  `localhost:6767/sse`.

  ZFontManager now leaves Affinity alone for the first 20 seconds after it
  appears, and if the link still fails it retries with a widening gap (10s,
  20s, 40s, up to two minutes) instead of reconnecting on every pass. A failed
  link is only reported after three consecutive attempts, so a slow start no
  longer raises an error you need to dismiss.

  One consequence worth knowing: fonts for a document open at launch are now
  activated a short time after Affinity starts rather than immediately.

  Reported by zeusextremachine on Windows 11 with Affinity 3.3.1. (#16)

- **The Affinity link is far less demanding in general.** Reviewing the above
  turned up three further problems in the same code:

  - Every poll reopened a session from scratch, retrying all three loopback
    spellings and up to three protocol versions each time. The working address
    and protocol are now remembered after the first success and tried first,
    so a healthy link is one connection rather than up to nine attempts. Both
    are forgotten again on failure, so a changed setup is still found.
  - Documents were re-queried every 10 seconds, each time with a complete
    handshake. That is now every 30 seconds.
  - A server that accepted the connection but did not report its own version
    string was treated as having refused every protocol version, and the link
    failed for no reason. Acceptance and the reported version are now tracked
    separately.

## [0.7.0] — 2026-10-12

### Added

- **Copy a font's name with one click.** Click the family name in the detail
  panel to copy it, or the PostScript name in the metadata list to copy that
  instead. Useful when an application has no font picker and expects you to
  type the name into a config file by hand. (#14)

- **System tray.** ZFontManager can now live in the tray. Three new settings
  under *System*:

  - **Close to tray** — the close button hides the window instead of quitting.
  - **Start with system** — launch at sign-in.
  - **Start minimised** — start in the tray without opening the window.

  All three are off by default, so nothing changes unless you turn them on.

  On Windows, left-click the tray icon to bring the window back and right-click
  for the menu. On macOS and Linux the menu opens on click, following each
  platform's convention — Linux desktops do not deliver tray click events to
  the application at all, so the menu is the way back. If the tray cannot be
  created, *Close to tray* stays inactive rather than leaving you with no way
  to reach the window. (#15)

### Changed

- Tauri updated from 2.11.5 to 2.12.3, which the autostart integration
  requires. This also moves the underlying webview layer (wry) from 0.55 to
  0.57.

## [0.6.1] — 2026-09-22

### Added

- **Show only your own fonts.** A new *Show* filter at the top of the filter
  menu switches between all fonts, system fonts, and the fonts you installed
  yourself. On a machine with several hundred system faces, finding the ones
  you added by hand no longer means scrolling past everything the OS shipped.
  It composes with the other filters, so you can narrow to your own fonts and
  then filter those by format, feature or character.

  Requested by a user who found their own fonts hard to pick out of the list.

## [0.6.0] — 2026-09-21

Everything here comes from one report by a tester running Fedora on a 1366x768
ThinkPad. 

### Added

- **Interface scale.** ZFontManager now measures the usable area of your screen
  at startup and picks a scale that fits the whole interface into it, so a
  small or low-resolution display shows the entire layout instead of a cropped
  one. Settings → Appearance → *Interface scale* overrides it: **Auto**, or a
  fixed 80–125% if you would rather decide, which also serves anyone on a large
  display who simply wants the interface bigger.
- **Reduce transparency.** A new Appearance setting that replaces the frosted
  glass with solid panels. It is easier to read, it is the accessible choice,
  and it removes the most expensive thing the app draws — which makes a real
  difference on older integrated graphics.
- **Filter by file format.** OpenType, TrueType, WOFF and WOFF2, in the filter
  menu alongside classification and language support.
- **Filter by typographic feature.** Swashes, stylistic alternates,
  discretionary ligatures, small caps, oldstyle figures and fractions. The
  feature list is now read while the library is indexed rather than only when a
  font is selected, so it can be filtered on. If you are hunting for faces with
  alternate letterforms, this is the fastest way to find them.
- **Find fonts containing a specific character.** Type any character into the
  filter menu and the library narrows to the fonts whose character map covers
  it. The search reads every font file, so it runs on demand rather than
  continuously, and it reports the codepoint it resolved your character to.
- **Glyph count.** Shown in the inspector, and available as a sort order.
- **Collapsible sidebar sections.** Browse, Collections and Tags each fold away,
  and stay folded between launches.
- **Sort by glyph count**, next to name, styles and size.

### Fixed

- **The window could open taller than the screen.** The default size is right
  for the displays the app was designed against, but nothing checked whether it
  fitted. On a 1366x768 screen roughly a hundred pixels of the app sat below
  the bottom edge once the desktop panel was counted, which among other things
  hid the inspector's Tags section. The window is now measured against the
  monitor's usable area — panels, docks and taskbars excluded — and clamped and
  centred to fit. The configured default is unchanged, so nothing moves on a
  display that was already big enough.
- **The context menu could not be scrolled.** It had no height limit, so with
  enough tags the "Tag all" menu grew past the screen and lost its top. It now
  scrolls, and can no longer be positioned off the top or left edge.
- **Panels turned unreadable when the compositor could not blur.** Every
  overlay — the context menu, Compare, Settings, the selection bar — was a
  ten-percent-white surface that relied entirely on a backdrop blur to become
  legible. Where that blur silently does nothing, the panel was a haze. The new
  *Reduce transparency* setting makes them solid.
- **No resize handles.** ZFontManager draws its own title bar, and drawing your
  own means the window has no resize border unless you provide one. There was
  none, so the edges were a one-pixel guessing game. All four edges and corners
  are now grabbable, with the right cursor on each. This affected Windows and
  macOS too.
- **The online font browser ignored the preview size slider**, rendering every
  preview at a fixed size while the rest of the library followed the control.

### Notes

- The tiny flickering squares reported on Intel HD 4000 with the crocus driver
  are not drawn by the app and were not reproducible away from that hardware.
  *Reduce transparency* removes the most likely trigger; if you see them, please
  try it and say whether it helps.

## [0.5.1] — 2026-09-19

### Fixed

- **The sidebar now scrolls.** It had no scroll region at all, so once Browse,
  Collections and Tags together grew taller than the window, everything past
  the bottom edge was silently cut off — the Tags section first, then Trash,
  About and Shortcuts. 0.4.0 made this easy to hit by adding four rows to
  Browse. Browse, Collections and Tags now scroll; Trash, About and Shortcuts
  stay pinned at the bottom. Affected every platform.
- The onboarding tour scrolls its target into view before drawing the
  spotlight, so a step can no longer point at something below the window edge.

## [0.5.0] — 2026-09-17

### Added

- **Online font browser.** Search nearly two thousand open-licence families —
  the whole Google Fonts catalogue — and add any of them to the library with
  one click, from a new *Online* section in the sidebar. Filter by category,
  licence and variable-only. Each family shows its designer, licence, a link to
  the full licence text and its Reserved Font Name before you download; the
  licence text is stored alongside the font. Downloaded families are tagged
  *Online* automatically and marked *In library* in the browser afterwards.

  This is the first feature that contacts a real server, so the rules are
  strict and enforced in one place. Off by default. Switching it on sends
  nothing — a request goes out only when you open the section and search or
  download; there is no background refresh and no probe on startup. The
  catalogue is fetched once from `api.fontsource.org` and cached for seven
  days; search runs locally against that cache, debounced, so the provider
  sees one request a week rather than one per keystroke. Font files and
  licences come from the `google/fonts` repository via
  `raw.githubusercontent.com` — the canonical source, and the only one that
  serves complete fonts rather than per-script web subsets. Both hosts are
  named under the toggle. Every request passes through a single client that
  refuses if the setting is off, rejects any host not on that two-entry list,
  follows no redirects, and identifies itself as ZFontManager.

  The licence shown is read from the repository directory the files are
  actually fetched from, so it is by construction the licence that ships beside
  the font; the catalogue's licence field only decides which directory to try
  first.

  Opening a family shows a live preview of your current sample text in that
  font. One face — the Regular — is fetched for the preview through the same
  gated client, and if you then add the family the download reuses that file
  rather than fetching it again. Closing the family without adding it removes
  the preview file.

  Bunny Fonts and Fontsource's own CDN were evaluated and rejected as download
  sources: both serve only WOFF/WOFF2 or per-script subsets, which Windows
  cannot install and which would put a dozen partial copies of each style in
  the OS. Fontshare was rejected because the ITF Free Font Licence forbids
  redistribution.

- **System fonts now say why they can't be turned off.** On Windows and macOS
  the operating system owns its own fonts, and until now a system font showed
  a dimmed activation toggle that looked switched on but did nothing. It now
  shows a small lock badge reading *OS*, with the full explanation on hover:
  managed by the operating system, can't be turned off. On Linux, where
  fontconfig can exclude any font, the toggle is unchanged.
- **Hide them entirely.** The filter menu gains *Hide fonts the OS won't let
  you turn off*, so the library can show only what you can actually act on.
  It counts toward the filter badge and clears with the other filters.

### Changed

- `reqwest` now carries a TLS backend (`rustls`, using the OS trust store). It
  was built without one, which was fine for the Affinity integration's loopback
  HTTP but would have failed on any `https://` request.

## [0.4.0] — 2026-09-16

### Added

- **Import modes.** Dropping fonts in now offers *Add to library* (the file
  stays where it is and is registered from there) or *Copy to system folder*
  (copied into the library folder, original removed). On Linux and macOS a
  linked font is linked into the font folder so the rest of the system can see
  it — the original is never moved or deleted.
- **Custom library folder** under Settings, for deciding where copied imports
  are stored.
- **Auto-activate for Affinity by Canva** (Windows and macOS). While Affinity
  runs, fonts its open documents ask for are switched on, and switched back
  off when it quits. Needs Affinity 3.2+ with *Model Context Protocol* enabled.
  Off by default. Talks only to `localhost:6767` — nothing leaves the machine.
- **Auto-activate imported fonts**, an opt-in Settings toggle for batches
  under 64 fonts.
- Sidebar filters for **Activated**, **Activated until close**, **Deactivated**,
  **Last imported** and **System fonts**, each reachable from the command
  palette.
- Duplicate detection on import: fonts already in the library are reported and
  skipped instead of being added twice.
- Per-file actions in the name-conflict panel.
- **Select every font in view** with <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>A</kbd>,
  or *Select all* in the command palette, so a whole library — or whatever the
  current filters and search have narrowed it to — can be activated or
  deactivated in one action, with undo.

### Fixed

- Imported fonts were reported to the interface as inactive even when
  *auto-activate imports* was on and they had in fact been activated, so the
  library showed the wrong state until the next rescan.
- The Affinity watcher enumerated every running process every two seconds even
  when the feature was switched off, which was the default. It now does that
  only while the feature is enabled, and never starts at all on Linux, where
  Affinity does not exist.
- Deactivating a font that had been added with *Add to library* moved the
  original file out of its folder on macOS. Linked fonts are now linked and
  unlinked instead, leaving the original untouched.
- Fonts added with *Add to library* were invisible to other applications on
  Linux and macOS, because they sat outside the directories those systems
  scan.
- Removing a font added with *Add to library* only unregistered it on Windows.
  On Linux and macOS the font stayed available to other applications after it
  had been removed from the library.
- Opening Settings probed for Affinity even when Affinity auto-activation was
  switched off. Nothing is contacted now unless the feature is on, and the
  panel says *Disabled* instead of reporting it as offline.
- The source badge in the name-conflict panel showed *Managed* and *User* in
  English in every language.

### Changed

- The Privacy section of the README now lists, in a table, every feature that
  can open a connection, what it contacts and whether anything leaves your
  machine. Today that is one row, it is off by default, and it is loopback.
- **`CONTRIBUTING.md`** now sets out what a contribution has to satisfy: it must
  work on Linux, Windows and macOS; a genuinely platform-bound feature has to be
  declared, gated, hidden on platforms it cannot serve, and written up in the
  README; and any new interface text has to land in all nine languages with the
  plural forms each one requires.
- README documents the new import modes, the Affinity integration, the
  state filters in the sidebar and the name-conflict panel, and the Privacy
  section now states the local-loopback exception instead of claiming no
  network activity at all.
- All eight translations are complete again: German, Spanish, French,
  Japanese, Portuguese (Brazil), Russian, Simplified and Traditional Chinese
  each cover every string, with the plural forms their language requires.

## [0.3.0] — 2026-09-11

### Added

- **Apply a font in Photoshop or Illustrator** (Windows and macOS). Right-click a
  family → *Apply in Photoshop…* / *Apply in Illustrator…*, or use the command
  palette with a family selected. ZFontManager talks to the *running* app
  (COM on Windows, AppleScript on macOS) and switches every selected text
  layer or text frame to the font; with nothing selected it adds a new text
  layer using the family name as sample text. A sleeping font is woken "until
  close" first, so auditioning never installs anything permanently. Every
  outcome is reported in a toast (applied with layer count, layer created,
  app not running, no open document, app hasn't refreshed its font list yet).
  **Not yet verified against a real Photoshop/Illustrator** — the app-side
  plumbing and scripts are tested up to the Adobe boundary only. Feedback
  welcome.
- Adding or removing a watched folder now indexes the library immediately,
  shows the progress inline in Settings, and reports what changed
  ("3 new fonts found", "4 fonts removed", or that no font files were found).
- Linux bundles (AppImage, .deb, .rpm) are now built by the GitHub Actions
  workflow alongside the Windows and macOS installers, and
  `prepare-release.mjs` refreshes the website download page and checksums.

### Fixed

- **Watched folders on Windows.** Fonts in a folder added in Settings were
  shown as active, could not be deactivated ("font not found in per-user
  registry"), and every card said "This format can't be previewed yet".
  - Activation is now driven by what Windows itself lists in the font
    registry (read through the Win32 API instead of scraping `reg.exe`
    output). Fonts from a watched folder start *inactive*; switching one on
    registers it for your user account right where it is — external drives
    included — and switching it off unregisters it, without errors when there
    was nothing to unregister. Original registry names are remembered so a
    round trip leaves the registry exactly as it was.
  - Fonts registered from outside the per-user font folder are loaded again
    at app start so they are available to other apps immediately.
  - Bulk activation keeps going past a failing file and always persists what
    was applied.
- **Previews for fonts outside the standard folders.** Watched folders (and
  on Linux `/usr/local/share/fonts`) were never allowed through the preview
  asset scope, so their fonts could not render. Every scanned folder is now
  allowed at startup and whenever the folder list changes.
- **Constant GPU load.** A perpetual background-gradient animation kept the
  compositor busy on every frame and forced the blurred sidebar and detail
  panel to re-blur continuously — up to ~50 % GPU on large displays and
  integrated GPUs. The gradient is now static; idle GPU use drops to zero.
- The in-app "Reduce motion" setting now also disables CSS animations
  (skeleton shimmer, toast flashes), not only the interface springs.
- macOS: a deactivated (parked) font lost its preview, glyph map and
  OpenType feature list because those were read from the original path.
- Registry entries ZFontManager writes on Windows now use the names Windows
  itself would use: `(OpenType)` for CFF files, every face named for
  collections, and a numbered suffix when a name is already taken.

### Changed

- All nine languages gained the strings for the features above.

## [0.2.0] and earlier

Earlier releases predate this changelog. Their installers remain available on
the [download page](https://zsync.eu/zfontmanager/).

[0.3.0]: https://github.com/TheHolyOneZ/ZFontManager/releases/tag/v0.3.0
[0.5.1]: https://github.com/TheHolyOneZ/ZFontManager/releases/tag/v0.5.1
[0.6.0]: https://github.com/TheHolyOneZ/ZFontManager/releases/tag/v0.6.0
