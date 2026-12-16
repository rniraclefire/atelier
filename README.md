<div align="center">
	<picture>
		<source media="(prefers-color-scheme: dark)" srcset="./.github/assets/wordmark-dark.svg" />
		<img src="./.github/assets/wordmark-light.svg" width="320px" alt="Atelier" />
	</picture>
	<br/>
	</small>
	<a href="https://discord.gg/CSZX3uTD2">
		<img alt="Discord" src="https://img.shields.io/discord/1578027178195554336?logo=discord&logoColor=white&label=Discord&color=5865F2&style=flat-square">
	</a>
	<a href="./LICENSE">
		<img alt="License" src="https://img.shields.io/github/license/rniraclefire/atelier?style=flat-square&label=License">
	</a>
	<img src="./.github/assets/thumbnail.png" alt="Editor view of Atelier"  />
</div>

Atelier is a high-fidelity, streamlined, and user-first workbench for Roblox developers.

- **Atelier is high-fidelity.**

    Atelier looks and behaves just like Roblox,
    thanks to Anime Vanguards' [ror](https://github.com/Anime-Vanguards/roblox-object-renderer),
    [ree](https://github.com/Anime-Vanguards/roblox-engine-emulator) and
    [rur](https://github.com/Anime-Vanguards/roblox-ui-renderer) runtimes.
    <br/>
    Atelier will also run many of the plugins you know and love.

- **Atelier is streamlined.**

    Atelier's user interface is unintrusive while performing better than Roblox Studio.
    <br/>
    Atelier will also boast an improved script editor alongside building tools.

- **Atelier is user-first.**

    Deck out your Atelier with a plethora of theming and
    customization options.
    <br/>
    Atelier is also [free-as-in-freedom](./LICENSE) open source software.

Atelier is a project by and for the collective Roblox community. Atelier is
currently under development, so any help is appreciated. [We have a contributing guide for those interested!](./CONTRIBUTING.md)

> [!WARNING]
>
> Atelier is a work in progress! Do not use in production yet.

## Progress

### Editor

- [x] Dockable panels
- [x] Theming, with color harmonies
- [ ] Place browser
- [ ] Status bar
- [ ] Menu bar
- [ ] Ribbon bar
- [ ] Settings UI

### Explorer

- [x] Instance tree with class icons
- [x] Fuzzy search
- [x] Inserting instances
- [ ] Deleting instances
- [ ] Drag to reparent
- [ ] Cut, copy, paste and duplicate

### Properties

- [x] Property list with fuzzy search
- [x] Value editors: booleans, numbers, strings, enums, Vector2, Vector3,
      CFrame, UDim, UDim2, Rect and NumberRange
- [x] Color picker
- [x] Context menu
- [ ] Attributes
- [ ] Tags

### Viewport

- [x] Rendering
- [x] Free camera
- [ ] Selecting instances in the viewport
- [ ] Building tools (move, scale, rotate)

### Scripting

- [ ] Output panel
- [ ] Script editor, ideally using Monaco
- [ ] External editor support
- [ ] Luau LSP
- [ ] Run user plugins

### Places

- [ ] Undo and redo
- [ ] Saving places
- [ ] Playtesting

### After 0.1

- [ ] Device emulator
- [ ] UI tools
- [ ] Fetch places from the cloud
- [ ] Publish to Roblox
- [ ] Atelier Multiplayer, like Live Share
- [ ] Multi-client playtesting

## Legal Notice

Copyright (C) 2026 Brooke Nguyen and the Atelier contributors

Atelier is free software: you can redistribute it and/or modify it under
the terms of the GNU General Public License as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later
version.

Atelier is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A
PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with
Atelier (see [LICENSE](./LICENSE)).

### Regarding Other Companies

Roblox, Roblox Studio and Luau are trademarks of Roblox Corporation registered
in the United States and in other countries.

Atelier is an independent project by Brooke Nguyen. It is not made, funded,
sponsored, endorsed, or otherwise affiliated by Roblox Corporation, Vortex
Interactive LLC or Luduvo Corporation, collectively referred as the Companies.

Atelier contains no proprietary code or assets from the Companies.

To work with your places, Atelier may:

- read textures, meshes and fonts from your own Roblox Studio or Roblox Player
  installation;
- download assets that a place uses from Roblox's servers and cache them on
  your computer;
- with consent, fetch places from Roblox and upload or publish places and assets
  to Roblox on your behalf; and
- send Roblox credentials you have set up, such as an Open Cloud API key, to
  Roblox and no one else, only to do the things above.

Use of Roblox content and services through Atelier remains subject to the
[Roblox Terms of Use](https://en.help.roblox.com/hc/en-us/articles/115004647846).

### Regarding Branding

The Atelier name, logo and wordmark (including the files in `.github/assets`) is
not licensed under the GPL or any other license in this project (as section 7(e)
of the GPL permits). All rights to them are reserved.
