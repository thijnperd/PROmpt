# Style research for PROmpt

This note records what the four PROmpt styles (Neumorphism, Y2K Futurism, McBling & DIY Social Web, Frutiger Aero & Web 2.0) are, where they come from, what hurts usability in each, and what to change in the app. It was checked on 30 December 2026 against the sources listed in each section. Claims without a reliable source are marked as such. CARI pages were read through the Wayback Machine because the live site blocks scripted requests.

---

## 1. Neumorphism (soft UI, 2020s)

### Findings

1. **Name.** "Neumorphism" is a portmanteau of *neo* and *skeuomorphism*, coined by Jason Kelly in 2019. [N1]
2. **Origin shot.** The look spread in 2020 after designer Alexander Plyuto posted a mobile-banking concept on Dribbble. Hype4 reports the shot passed 3,000 likes; Webflow says most people trace the style's birth to that 2020 post. [N2][N3]
3. **Widget studies.** The PROmpt README credits the neumorphic widget look to Ibrahim Asiri's Dribbble studies (Pomodoro and music widgets). This is a design reference, not a standards document. [N6]
4. **Material rule.** Elements are the same colour as the background and are separated only by two shadows: a light one at negative offsets and a dark one at positive offsets. The background must be tinted (not pure black or pure white) so both shadows are visible. [N3]
5. **Raised vs sunken.** Raised shapes read as pressable buttons; sunken or hollow shapes read as input fields. NN/g calls this a long-standing signifier in graphical interfaces. [N4]
6. **Criticism.** Neumorphism is widely criticised for low contrast, accessibility problems, and difficulty of implementation; designer uptake fell by 2021 as glassmorphism rose. Hype4 notes that when figure and background share a colour there is "no contrast to measure" for boundaries. [N1][N3]
7. **Adoption.** Apple's macOS Big Sur (November 2020) used neumorphic cues in app icons and translucency, but did not adopt the style wholesale. [N1][N2]

### What to change in PROmpt (Neumorphism)

- [ ] **One light source, no exceptions.** Every raised surface uses a light highlight at the top-left and a shadow at the bottom-right. Audit `paint.rs` for shadows with a positive x offset that are darker at the top-left, and for inset wells whose inner shadow falls the wrong way.
- [ ] **Press = sunken.** On pointer-down, draw primary, dark and soft buttons as inset (inner shadow top-left) instead of only darkening the fill. This keeps the raised/sunken contract from finding 5.
- [ ] **Keep neumorphism off long reading surfaces.** Use flat or barely raised panels for prompt output and cards; reserve the double shadow for controls, trays, chips and the style card. This limits the contrast cost from finding 6.
- [ ] **Contrast guardrails.** Body ink `#141518` on panel `#E4E7EC` is about 13:1 and muted `#545A64` is about 5.6:1 — both pass WCAG AA. Do not soften `muted` further. White on accent `#C8431A` is about 4.9:1: keep white accent text at 12 px or larger and never put white text on `accent_hi` `#FF7A3F` (about 2.3:1).
- [ ] **Focus ring that is not a shadow.** Add a 2 px outer ring in a saturated blue (`focus` `#1B5FD0`) with a 1–2 px offset on keyboard focus for buttons, switches, chips, tabs and cards. Shadows are too soft to serve as focus indicators.
- [ ] **Pressed/disabled states for chips and toggles.** Inactive toggles in the current build read well (sunken track, white knob). Add a slight "pressed in" state to the active preset chip and to "Add to prompt" so physical feedback is consistent.

### Sources

- [N1] Wikipedia, "Neumorphism": https://en.wikipedia.org/wiki/Neumorphism
- [N2] Webflow Blog, "The rise and fall of neumorphism": https://webflow.com/blog/neumorphism
- [N3] Hype4 Academy, "Neumorphism in user interfaces": https://hype4.academy/articles/design/neumorphism-in-user-interfaces
- [N4] Nielsen Norman Group, "Flat Design: Its Origins, Its Problems, and Why Flat 2.0 Is the Future" (Kate Moran, 2015): https://www.nngroup.com/articles/flat-design/
- [N5] Nielsen Norman Group, "Skeuomorphism" (Megan Chan, 2024): https://www.nngroup.com/articles/skeuomorphism/
- [N6] Ibrahim Asiri on Dribbble: https://dribbble.com/iAsiri

---

## 2. Y2K Futurism (late 1990s – early 2000s)

### Findings

1. **Era and name.** "Y2K" comes from the year-2000 bug; the acronym is attributed to programmer David Eddy. CARI dates the Y2K Aesthetic to roughly the late 1990s to early 2000s, and Wikipedia places it as the predecessor of Frutiger Aero. [Y1][Y2]
2. **Materials.** Y2K is a retrofuturistic style built on metallic materials ("chromecore"), blobjects, and reflective surfaces. The Wikipedia article also lists gradients, 3D elements, and metallic or glossy effects in its graphic design, plus bright lime, orange, and hot pink paired with sleek whites and chrome. [Y1][Y2]
3. **CARI description.** CARI's page describes "a time when the future was tight leather pants, silver eyeshadow, shiny clothing, oakleys, gradients, and blobby electronics". [Y2]
4. **Design lineage.** The Designers Republic (Sheffield, 1986–2009), known for WipEout poster art and electronic-music sleeves, is "sometimes associated with popularizing Y2K futurism". [Y1][Y3]
5. **Not Vaporwave.** Vaporwave emerged in the early 2010s as a music microgenre and aesthetic built on slowed-down 1980s–90s smooth jazz, elevator music and lounge samples with a nostalgic or satirical take on consumer capitalism. Techno fonts and HUD overlays do not come from Vaporwave. [Y4]
6. **Not Frutiger Aero.** Y2K is loud, metallic and retrofuturistic; Frutiger Aero (mid-2000s to early 2010s) is glossy, nature-friendly and skeuomorphic. Wikipedia contrasts the two directly and notes that Frutiger Aero succeeded Y2K. [Y1][Y5]
7. **HUD and techno type (weak source).** "HUD overlay + techno type + scanlines" is a reading from retro-UI revivals and game interfaces, not a documented standard. The only factual anchor is that a head-up display presents data transparently without the user looking away from their view. Treat HUD chrome as decoration, not as evidence of a rule. [Y6]

### What to change in PROmpt (Y2K Futurism)

- [ ] **Give the three workspace panes a real HUD body.** Today the prompt, output and controls panes are light chrome slabs, which reads closer to 2001 brushed-metal skins than to Y2K "liquid metal HUD". Keep chrome for frames, title bars, toolbars and buttons, but let the dark wells (prompt and output text) take more of the pane area, with the chrome reduced to a beveled rim around them.
- [ ] **Scanlines and grid only in dark areas.** The HUD grid is already painted on the central backdrop. Add a 1 px scanline every 3–4 px at very low alpha inside dark wells and the dark date card, never behind light-panel text. Keep it static (no rolling scan bar) so it does not compete with reading.
- [ ] **Limit Silkscreen to labels and readouts.** Use the pixel font only for all-caps micro-labels at 8 px or larger (counts, section tags, status bar). Never set sentences in it. Chakra Petch is a good body face; keep Orbitron for short display words only because it is very wide.
- [ ] **Reserve acid lime for the next action and active state.** Lime currently appears on the Copy button, the active preset underline, switch tracks, `LIVE`-style pills and the Y2K preview. Cut one or two of these so the primary action on screen is the only fully saturated lime element. Use ice cyan for secondary highlights.
- [ ] **Specular sweep on hover.** A Y2K chrome button should catch light: on hover, draw a single diagonal white band (clipped to the button) at about 12–18% alpha that slides once over ~160 ms. Respect "Animate surfaces": when off, draw the highlight statically.
- [ ] **Hard, square geometry.** Keep 4 px corner radii (already in `Theme`), square-cornered tabs and cut corners. Do not let the Y2K style inherit any rounded macOS-like pill from another theme through `BtnKind::Soft` (it currently falls through to `Surface::Chip`, which is fine — keep it that way).
- [ ] **Focus ring.** Use a 2 px ice-cyan outer ring plus a 1 px dark inner ring so focus is visible on both chrome and near-black surfaces.

### Sources

- [Y1] Wikipedia, "Y2K aesthetic": https://en.wikipedia.org/wiki/Y2K_aesthetic
- [Y2] Consumer Aesthetics Research Institute, "Y2K Aesthetic" (Wayback, 2025): https://web.archive.org/web/2025/https://cari.institute/aesthetics/y2k-aesthetic
- [Y3] Wikipedia, "The Designers Republic": https://en.wikipedia.org/wiki/The_Designers_Republic
- [Y4] Wikipedia, "Vaporwave": https://en.wikipedia.org/wiki/Vaporwave
- [Y5] Wikipedia, "Frutiger Aero": https://en.wikipedia.org/wiki/Frutiger_Aero
- [Y6] Wikipedia, "Head-up display": https://en.wikipedia.org/wiki/Head-up_display

---

## 3. McBling & DIY Social Web (early – late 2000s)

### Findings

1. **Era and definition.** CARI dates McBling to roughly 2000–2008 and calls it "a hard shift away from the minimalist futurism of the Y2K Aesthetic era towards maximalist remixes of mainly 1970s and early 1980s trends & motifs". Its list includes aspirational luxury, bedazzled electronics, overly flourishy vector art, grunge effects on "gothic" fonts, bling, and pink. [M1]
2. **Name.** "McBling" combines the "Mc" prefix (as in McDonald's) with "bling", signalling corporate excess. [M1]
3. **DIY social web.** MySpace let users customise the background, look and feel of their pages, and third-party sites sold layouts to personalise profiles (users could paste HTML/CSS into profile fields). Wikipedia records both facts. [M2]
4. **Glitter text and stickers (weak source).** "Glitter graphics" and cursor/glitter generators were a MySpace-era practice, but no first-party archive was reached during this research. Treat glitter, stars and hearts as part of the folk style, not as a documented rule.
5. **Contrast trap.** Hot pink `#FF2F8F` with white text measures about 3.5:1, below the 4.5:1 AA minimum for normal-size text; deep pink `#C2126A` with white measures about 5.9:1. [W1]

### What to change in PROmpt (McBling & DIY Social Web)

- [ ] **Fix primary button contrast.** White text on McBling `accent` `#FF2F8F` is about 3.5:1 at 11–12 px bold. Fill primary buttons ("Copy", "Done", "Add to prompt" if accent) with `accent_deep` `#C2126A` (about 5.9:1 with white) and keep the bright pink as the top gloss cap, border glow and hover tint. The same applies to the "ACTIVE" badge: use dark text on gold, or deep pink with white.
- [ ] **Script for titles only.** Pacifico works for the word-art page titles and short mode names. Do not use it for the sidebar style card name when it wraps to two lines at 13.5 px — use Fredoka Semi there, or truncate to "McBling". Keep body copy in Fredoka/Comic Neue at 11 px or larger.
- [ ] **Sticker system.** Add two or three static stickers that reinforce tasks rather than decorate everything: a gold star on the active style card, a heart count chip next to the habit/template totals in the Library header, and a small "xoxo" seal in the sidebar footer. Keep them out of text columns.
- [ ] **Glitter only where it cannot hurt reading.** Keep the dotted glitter on the pink backdrop and card margins (top-right corner, outside the padded text column). Never place sparkles under body text. The animated sparkles must stop when "Animate surfaces" is off.
- [ ] **Word-art display title.** The red offset shadow used by `display_title` matches the era. Add a 1 px white rim under the red shadow so the title holds up on the pink backdrop, and keep the shadow offset at 1.5 px so it does not blur the letterforms.
- [ ] **Dark "emo" card grammar.** The black cards with blood-red 2 px borders plus a thin inner pink line are the right contrast to the pink side. Extend that grammar to the dark date card in the sidebar (red glow, pink mono labels) so the two halves of the style meet.
- [ ] **Focus ring.** Deep pink `#B3125F` 2 px outer ring with a white inner rim. Visible on pink panels, white cards and black trays.

### Sources

- [M1] Consumer Aesthetics Research Institute, "McBling (2000s)" (Wayback, 2025): https://web.archive.org/web/2025/https://cari.institute/aesthetics/mcbling
- [M2] Wikipedia, "Myspace": https://en.wikipedia.org/wiki/Myspace
- [W1] W3C, Web Content Accessibility Guidelines (WCAG) 2.2, SC 1.4.3 Contrast (Minimum): https://www.w3.org/TR/WCAG22/

---

## 4. Frutiger Aero & Web 2.0 (mid-2000s – early 2010s)

### Findings

1. **Era and name.** Frutiger Aero was prevalent from the mid-2000s to the early 2010s, succeeding the Y2K aesthetic. The name combines the Frutiger typeface with Windows Aero, Microsoft's Windows Vista/7 design language; CARI credits Sofi Xian and Froyo Tam, and the look was also called "Web 2.0 Gloss". [A1][A2][A3]
2. **Themes.** It is optimistic about technology in harmony with nature: blue skies, grass, aurorae, lens flares, bokeh, water and tropical fish, with glossy textures, 3D graphics and skeuomorphic elements. [A1][A2]
3. **CARI motifs.** Skeuomorphism in UI/UX, glossy design, Frutiger/humanist sans-serif typefaces, tertiary colour palettes, glassy/transparent materials, aurora and bokeh photography, macro photographs of grass. [A2]
4. **Windows Aero.** Windows Vista (2006) and Windows 7 (2009) used the Desktop Window Manager for glass effects with blurred, tinted transparency on window frames; users could switch glass between opaque and transparent. [A3]
5. **Aqua (Mac OS X).** Apple's Aqua (2000) was "themed to replicate water" with droplet-like components and heavy use of reflective effects and translucency; it was revised to flat design by 2013. Glassmorphism (coined 2020) is described as a successor to neumorphism and uses semi-transparent panels with background blur. [A4][A5]
6. **Readability trap.** Transparent surfaces only stay legible when the text underneath has enough contrast against the busiest part of the backdrop. WCAG AA asks 4.5:1 for normal text and 3:1 for large text; the Aero `accent` `#128FD8` with white text measures about 3.5:1. [W1]

### What to change in PROmpt (Frutiger Aero & Web 2.0)

- [ ] **Fix primary button contrast.** White on `accent` `#128FD8` is about 3.5:1. Use a deep aqua fill (`accent_deep` `#0A6A9E`, about 5.9:1 with white) for "Copy", "Done" and other primary buttons, and keep the bright cyan gloss cap on the top half plus the white rim. The glossy gel look survives; the text becomes readable.
- [ ] **Glass needs an edge.** Every translucent panel already has a 1 px white rim and an outer shadow. Add the Aqua-style inner glow at the top: a 1 px inner white line 3 px inside the top edge, at about 60% alpha, and a 1 px inner aqua-dark line at the bottom edge. This separates overlapping glass cards (library cards over the page glass) without more opacity.
- [ ] **Quieter backdrop under text.** Keep the shader brightest and most saturated around the edges and behind the sidebar, and pull the background behind the three workspace panes toward a deeper aqua (more blur-like low-frequency gradient, fewer bright caustic streaks). The glass panels over it then stay at 150–168/255 white and small muted text still reads.
- [ ] **Glassmorphism depth rule.** Nearer surfaces should look lighter, not just more shadowed: cards 186/255 white over panels 168/255 over wells 150/255 is the right ladder — keep it, and do not add a fourth translucent tier.
- [ ] **Gel pill states.** Give primary and chip-on buttons a rounded gel look (already half-pill; add a soft bottom inner shadow in `accent_deep` at 25% alpha and a thin specular dot near the top-left). Hover can raise the gloss alpha slightly; pressed flattens the gloss to 30%.
- [ ] **Bubbles stay outside content.** Bubbles are a core motif; draw them in the backdrop and in the Settings preview only, never inside cards or wells where they read as dirt on the screen.
- [ ] **Typography.** Nunito Sans (humanist, rounded) is the right match for the Frutiger/humanist reference. Keep headings at 700/800 and body at 11 px or larger; avoid pure grey for muted text over glass — use the teal-tinted `muted` `#386276`, which holds contrast on aqua.
- [ ] **Focus ring.** Deep aqua 2 px outer ring with a white outer halo so it reads on both glass and the dark teal trays.

### Sources

- [A1] Wikipedia, "Frutiger Aero": https://en.wikipedia.org/wiki/Frutiger_Aero
- [A2] Consumer Aesthetics Research Institute, "Frutiger Aero (2000s)" (Wayback, 2025): https://web.archive.org/web/2025/https://cari.institute/aesthetics/frutiger-aero
- [A3] Wikipedia, "Windows Aero": https://en.wikipedia.org/wiki/Windows_Aero
- [A4] Wikipedia, "Aqua (user interface)": <https://en.wikipedia.org/wiki/Aqua_(user_interface)>
- [A5] Wikipedia, "Glassmorphism": https://en.wikipedia.org/wiki/Glassmorphism
- [W1] W3C, WCAG 2.2, SC 1.4.3: https://www.w3.org/TR/WCAG22/

---

## 5. UX principles across all styles

These rules apply to every style. They come from WCAG 2.2 and from Nielsen Norman Group's usability research, not from any aesthetic.

1. **Text contrast (AA).** Text needs 4.5:1 against its background; large text (24 px, or 18.66 px bold) needs 3:1. Contrast is not rounded up: 4.49:1 fails. Check computed pairs, not intent. [W1][W2]
2. **Non-text contrast (AA).** Boundaries and states of controls (switch tracks, toggle knobs, chip outlines, focus rings, selection fills) need 3:1 against adjacent colours. [W1]
3. **Focus visible (AA) and focus appearance (AAA).** Keyboard focus must be visible; the strongest target is an indicator at least as large as a 2 CSS px perimeter of the control with 3:1 contrast between the focused and unfocused states. egui draws its own focus stroke only for stock widgets — custom-painted buttons, switches, chips, tabs and cards must paint their own ring. [W1]
4. **Focus not obscured (AA).** The Settings modal already dims the page behind it; make sure the focused tile is never fully hidden by the modal's own footer or scroll container. [W1]
5. **Target size (AA).** Pointer targets should be at least 24 × 24 CSS px, or spaced so a 24 px circle around each does not overlap another. Switches are 46 × 26 (pass); preset segment buttons are 30 px tall (pass); check icon-only buttons (source-link chips, the "Change style in Settings" link, the sidebar nav rows) and give them 28 px height minimum. [W1]
6. **Motion can be turned off.** Moving content that starts automatically, lasts more than 5 s and sits beside other content needs a pause/stop/hide control; animation triggered by interaction must be disableable. The "Animate surfaces" switch covers the shader backdrops — make sure it also stops any new sparkle, specular sweep or bubble drift. Animated effects should start within 0.1 s of the action they explain, and animations seen repeatedly should be dropped or shortened because they get in the way. [W1][W3]
7. **Raised = pressable, sunken = input.** This signifier predates all four styles and is what makes a button look like a button. Any style that flattens it (neumorphism at low contrast, flat ghost buttons) must add a second cue: an icon, a fill, a label that names the action, or a visible border. Offering a ghost (text-only) button for a secondary action is fine; never use it for the only path to a task. [N4]
8. **Skeuomorphism works as a learning aid.** Real-world resemblance helps users guess how a control behaves (a knob turns, a switch slides). Keep the physical cues functional and drop the ones that are only texture. [N5]
9. **Visibility of system status.** Every style should show the same statuses in the same places: active style, active view, active preset, on/off count, toast feedback, saved state. The current layout already does this — do not let a style's decoration cover the status bar or the "N OF M ON" count.
10. **Consistency across styles.** Switching style changes the skin, not the workflow: same labels ("Copy", "Save .md", "Add to prompt"), same order of controls, same keyboard behaviour. Do not let one style rename a control for flavour.
11. **Keyboard parity.** Custom-painted controls built on `Sense::click` need Enter/Space activation and a visible focus ring. Check preset segments, category chips, style tiles, switches and "Copy"/"Save .md" with the keyboard only; egui handles stock widgets, not painted rects.
12. **Text never sits on a live shader.** Panels, wells and cards carry text; the shader stays behind them. Where text must sit on a translucent surface (Aero panels, Y2K chrome), hold the surface opacity and ink contrast at AA levels in the style's `Theme`.
13. **One primary action per view.** Each view has one accent-filled button (Copy on Forge, Done in Settings, Add to prompt on cards is repeated by list design). Limiting lime (Y2K) and hot pink (McBling) to that action keeps the accent meaningful.

### Sources

- [W1] W3C, WCAG 2.2 (SC 1.4.3, 1.4.11, 2.2.2, 2.3.3, 2.4.7, 2.4.11, 2.4.13, 2.5.8): https://www.w3.org/TR/WCAG22/
- [W2] WebAIM, "Contrast and Color Accessibility": https://webaim.org/articles/contrast/
- [W3] Nielsen Norman Group, "Animation Usability" (2014): https://www.nngroup.com/articles/animation-usability/
- [N4] Nielsen Norman Group, "Flat Design: Its Origins, Its Problems, and Why Flat 2.0 Is the Future": https://www.nngroup.com/articles/flat-design/
- [N5] Nielsen Norman Group, "Skeuomorphism" (Megan Chan, 2024): https://www.nngroup.com/articles/skeuomorphism/

---

## 6. Priority order for a first pass

1. **Contrast fixes:** McBling and Aero primary button fills to `accent_deep` (both fail 4.5:1 with white text today).
2. **Focus rings for every custom control in every style** (WCAG 2.4.7). Pick the ring colour per style (blue, ice cyan, deep pink, deep aqua) and add it to `paint::button`, `paint::switch`, preset segments, chips, nav rows and tiles.
3. **Y2K:** darken the pane bodies (more HUD, less chrome slab), add static scanlines in dark wells, trim lime to the primary action.
4. **Neumorphism:** pressed = sunken on buttons; flat reading surfaces.
5. **McBling:** stickers (star, heart chip, xoxo seal), Fredoka for the sidebar style card name, animated sparkles obey "Animate surfaces".
6. **Aero:** inner glass rim, quieter shader under workspace panes, gel states on primary buttons.
7. **Motion:** make sure "Animate surfaces" disables every new animation; add the one-shot specular sweep on Y2K buttons only when it is on.
