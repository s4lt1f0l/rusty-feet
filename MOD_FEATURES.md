# SkyBlock Mod Feature Comparison

Merged, deduplicated feature list across **IQ** (`iqaddons/IQ`), **Phantom Addons** (`PhantomOrigin/Phantom-Addons`), **Odin** (`odtheking/Odin`), **Devonian** (`Synnerz/devonian`), **Noamm** (`Noamm9/NoammAddons`), and **NoFrills** (`WhatYouThing/NoFrills`).

Sources: GitHub repository file trees (1,067 feature/module files) and README documentation as inspected on 2026-12-27. Duplicate or overlapping features are merged into a single row.

---

## 1. Dungeons (Catacombs)

| Feature | Description | Mods |
| --- | --- | --- |
| Dungeon Map | Interactive dungeon map overlay with room/door scanning, room prediction, and completion state. | Odin, Devonian, Noamm, NoFrills |
| Dungeon Room Name & Clear Status | Displays current room name and whether the room/secrets are cleared, plus insta-clear alerts. | Odin, Devonian |
| Dungeon Score Calculator & Alert | Tracks live run score (secrets, crypts, deaths, bonus score) and alerts at 270/300 score milestones. | Odin, Devonian, Noamm, NoFrills |
| Bonus Score / Shard Score Message | Announces bonus score gained from attribute shards or milestones. | NoFrills |
| Crypts, Deaths, Milestone & Puzzles HUD | Dedicated HUD counters for crypts, deaths, class milestone, and puzzle status. | Odin, Devonian |
| Blessings Display | Shows active dungeon blessing levels (Power, etc.) on the HUD. | Odin, Devonian, Noamm, NoFrills |
| Secret Counter & Team Secret Stats | Tracks secrets collected per run and per teammate. | Odin, Devonian |
| Secret Waypoints & Custom Dungeon Waypoints | Built-in secret waypoints plus custom waypoint packs, editor, and per-room spatial markers. | Odin, Devonian, Noamm |
| Secret Clicked Box & Chime | Highlights clicked secret blocks/chests and plays configurable sounds when secrets are collected. | Odin, Devonian, Noamm, NoFrills |
| Secret Tick Timer | Displays a tick countdown for secret/chest interactions. | Devonian |
| Dungeon Breaker Charges / Display | Shows remaining Dungeon Breaker charges/helper info. | Odin, Devonian, Noamm |
| Starred Mob & Hidden Mob Highlight / ESP | Highlights starred mobs, minibosses, iced mobs, and hidden mobs (e.g. shadow assassins). | Odin, Devonian, Noamm, NoFrills |
| Secret Bat Highlight | Highlights secret bats in dungeon rooms. | Devonian, NoFrills |
| Teammate Highlight / ESP & Class Colors | Highlights dungeon party members with class colors and class nametags. | Odin, Devonian, Noamm, NoFrills |
| Door & Portal Highlight / ESP | Highlights wither/blood doors and colors portals based on status. | Odin, Devonian, Noamm |
| Door / Wither / Blood Key Pickup Alert | Alerts and highlights dropped or picked up Wither and Blood keys. | Devonian, Noamm, NoFrills |
| Mimic & Prince Killed Alert / Box | Boxes mimic chests and sends chat alerts when Mimic or Prince is killed. | Odin, Devonian, NoFrills |
| Spirit Leap Menu / Overlay & Keybinds | Custom grid/map/wheel Spirit Leap UI, leap hotkeys, and leap chat messages. | Odin, Devonian, Noamm, NoFrills |
| Leap Counter | Counts how many teammates have leaped during F7/M7 boss phases. | Devonian, Noamm |
| Blood Camp Helper & Watcher Timers | Tracks Blood Room Watcher spawns, splits, boss bar, and kill alerts. | Odin, Devonian, Noamm |
| Run & Boss Splits / Extra Stats | Phase-by-phase run/boss timers and extra end-of-run statistics. | Odin, Devonian, Noamm |
| Run & Loot Logger / Leaderboard | Persists dungeon run logs, loot history, and Devonian leaderboard stats. | Devonian |
| Auto Architect Draft | Automatically pulls/uses Architect's First Draft on failed puzzles. | Devonian, Noamm |
| Auto Boom / Door Tweaks | Utilities for dungeon doors and explosives (`AutoBoom`, `IHateDoors`, `DoorFix`). | Noamm |
| Dungeon Room Alerts & Rare Mob Drop Alerts | Alerts on room events or rare dungeon mob drops (with option to mute drop sounds). | Devonian, Noamm |
| Salvage Overlay | Highlights dungeon items that are safe to salvage. | Noamm |
| Dungeon Chest Value / Profit | Calculates profit/value for dungeon reward chests before opening. | Devonian, Noamm, NoFrills |
| Croesus / Unopened Chest Helper | Highlights unopened/already-opened chests in Croesus menus and tracks chest count. | IQ, Odin, Devonian, NoFrills |
| Dungeon Hiders (Fairy, Orbs, Sheep, Passive, Skulls, Archer) | Hides distracting dungeon visuals such as healer orbs, fairies, sheep, soulweaver skulls, and archer passive. | Devonian, NoFrills |
| Mage Beam Visualizer | Customizes or highlights the Mage Beam attack. | Odin, Devonian, Noamm |
| Invincibility / Mask Timers (Bonzo, Spirit, Phoenix) | Displays active/cooldown timers for Bonzo's Mask, Spirit Mask, and Phoenix Pet procs. | Odin, Devonian, Noamm, NoFrills |
| Fire Freeze Timer | Displays a timer for Fire Freeze Staff timing in boss fights. | Devonian |
| Last Breath Pull Sound / No Ability CD Sound | Audio tweaks for Last Breath pulls and ability cooldown spam. | Devonian |
| F4 Spirit Bear Timer / Highlight & Spirit Bow | Tracks Spirit Bear respawn/highlight, Spirit Bow highlight, and kill counters on F4/M4. | Odin, Devonian, Noamm, NoFrills |
| F5 Livid Solver | Identifies, highlights, and traces the real Livid (option to hide wrong ones). | Odin, Devonian, Noamm, NoFrills |
| F6 Terracotta Respawn Timer | Displays respawn/gyro timers for Terracottas and final giants in F6/M6. | Odin, Devonian, Noamm, NoFrills |
| Blaze Puzzle Solver | Solves Higher or Lower blaze shooting order. | Odin, Devonian, Noamm |
| Boulder Puzzle Solver | Highlights the optimal chest-pushing path for Boulder. | Odin, Devonian, Noamm |
| Creeper Beams Puzzle Solver | Highlights matching Creeper Beam pairs (plus ding sound). | Odin, Devonian, Noamm |
| Ice Fill & Ice Path Solvers | Shows the solution path for Ice Fill and Ice Path puzzles. | Odin, Devonian, Noamm |
| Quiz / Trivia Solver | Highlights the correct answer in Trivia and tracks trivia splits. | Odin, Devonian, Noamm |
| Teleport Maze Solver | Highlights correct/visited teleport pads in Teleport Maze. | Odin, Devonian, Noamm |
| Three Weirdos Solver | Identifies the winning NPC/chest in Three Weirdos. | Odin, Devonian, Noamm |
| Tic Tac Toe Solver | Highlights the optimal move in Tic Tac Toe. | Odin, Devonian, Noamm |
| Water Board Solver | Computes lever order and timing for Water Board. | Odin, Devonian, Noamm |
| Puzzle Timers | Tracks solve duration for dungeon puzzles. | Devonian |
| F7/M7 Terminal Solvers & Custom Term GUI | Solves all F7/M7 terminals with wrong-click blocking, custom scale/GUI, drop-key, and completion hiders. | Odin, Devonian, Noamm, NoFrills |
| F7/M7 Terminal Simulator | Interactive in-game practice simulator for all terminal types. | Odin, Noamm |
| F7/M7 Terminal Status, Times, Breakdown & ESP | Tracks teammate terminal status, solve times, phase breakdown, and terminal hitboxes/ESP. | Odin, Devonian, Noamm |
| Auto Terminal / Human Click Order | Automated terminal clicking utility *(flag: disallowed on Hypixel)*. | Noamm |
| F7/M7 Melody Alert, Display & Keybinds | Announces Melody progress, compact melody messages, and custom Melody click keys. | Odin, Devonian, Noamm, NoFrills |
| F7/M7 Simon Says Solver & Progress | Highlights button order, blocks wrong first click, and shows progress display. | Odin, Devonian, Noamm, NoFrills |
| F7/M7 Arrow Align Solver | Shows rotation counts/solutions for the Arrow Align device. | Odin, Noamm, NoFrills |
| F7/M7 Arrows / Sharpshooter Device Solver | Highlights targets/progress for the Arrows / Sharpshooter device. | Odin, Devonian, NoFrills |
| F7/M7 I4 Helper / Auto I4 | Helpers for the F7/M7 I4 device *(flag: AutoI4 disallowed on Hypixel)*. | Noamm |
| F7/M7 Tick, Pad, Goldor Frenzy & Death Tick Timers | Displays precise tick timers for Storm pads, Goldor start/frenzy, and death ticks. | Odin, Devonian, Noamm, NoFrills |
| F7/M7 Gate, Platform, Crystal & Wither Highlights | Highlights Storm/Goldor gates, platforms, Maxor crystals, and Wither bosses. | Devonian, Noamm, NoFrills |
| F7/M7 Position Messages & Titles | Announces key F7/M7 positions (ee2/ee3/core) and displays custom phase titles. | Devonian, Noamm |
| F7/M7 Debuff Helper & Hate Diorite | Helper callouts for debuffs and hiding/replacing Storm diorite blocks. | Noamm |
| F7/M7 Cancel Boss Sounds | Mutes loud F7/M7 boss sound effects. | Devonian |
| M7 Wither Dragons Tracker, Boxes, Health & Spawn Timer | Tracks dragon spawns, HP, hit count, boxes, recoloring, stack aimer, and hides dying dragons/Wither King. | Odin, Devonian, Noamm, NoFrills |
| M7 King Relics Timer & Highlight | Highlights relic pickup/cauldron locations and tracks relic placement timing. | Odin, Devonian, Noamm, NoFrills |
| Auto GFS / Supply Refill (Dungeons) | Pulls dungeon items (pearls, spirit leaps, superboom, poisons for M7 dragons) from sacks. | Phantom Addons, Devonian, Noamm |
| Party Finder Enhancements & Auto-Kick | Shift previews, stats, highlights, right-click actions, dupe class / not-full alerts, and dodge/shitter lists. | IQ, Phantom Addons, Odin, Devonian, Noamm, NoFrills |
| Quick Close Chest / Secret | Closes reward/secret chests rapidly with a keybind or automatically. | Devonian, NoFrills |

---

## 2. Kuudra

| Feature | Description | Mods |
| --- | --- | --- |
| Pearl Waypoints & Throw Timers | Dynamic stand/landing spots and tick/ping-aware throw timing for Kuudra pearls. | IQ, Phantom Addons, Odin |
| Double Pearl Warning & Pearl Cancel Helper | Warns about double-pearl throws and helps cancel/time supply pearls. | Phantom Addons |
| Supply Waypoints, Beacons & Highlights | Real-time beacons/highlights on dropped and giant-carried supplies. | IQ, Phantom Addons, Odin, NoFrills |
| Supply Progress Widget & Timers | Movable 0/6 supply progress HUD, pickup timers, start timer, and placement efficiency tracker. | IQ, Phantom Addons, Odin |
| Smooth Crate Pickup HUD | Visual bar/HUD tracking crate pickup progress smoothly. | Phantom Addons |
| Crate Priority HUD | Displays priority order for which supply crate to pick up next. | IQ, Phantom Addons, Devonian, NoFrills |
| No Pre Alert & Second Supply Alert | Announces missing pre-supplies and second supply locations (Shop/X/Cannon/Square) to party chat. | IQ, Phantom Addons, Odin, NoFrills |
| Already Picking / Supply Dropped / Custom Supply Message | Warns if another player is picking your crate and posts custom recovery messages. | IQ, Phantom Addons |
| Supply Giant Hitbox & Pull Predictor | Highlights giant hitboxes/pull radius and alerts when recovering inside giant range. | IQ, Phantom Addons |
| Tentacle Grab Warning & Reach Highlight | Predicts tentacle grab range, remembers tentacle spots, and warns when inside reach. | Phantom Addons |
| Etherwarp Waypoints (Kuudra) | Shows optimal etherwarp teleport targets during supply and stun phases. | IQ, Phantom Addons |
| Waypoint Lines / Tracers | Draws lines connecting you to active Kuudra waypoints. | Phantom Addons |
| Drop-Off & Pile Waypoints / Highlights | Highlights supply drop-off spots and remaining build piles. | IQ, Phantom Addons, Odin, NoFrills |
| Build Helper Waypoints & Progress HUD | Color-coded pile progress (red→green), overall build %, fresh count, and ETA. | IQ, Phantom Addons, Odin, NoFrills |
| Fresh Message, Timers, Countdown & Highlight | Announces fresh %, shows overhead fresher timers, personal fresh countdown HUD, and glows fresh players. | IQ, Phantom Addons, Odin, NoFrills |
| Elle Highlight & Hide Elle Dialogue | Highlights Elle during build and hides repetitive Elle chat dialogue. | IQ, Phantom Addons |
| Ballista Build Sound Replace | Replaces loud ballista building sound effects. | IQ |
| Stun Waypoints / Preview & Stun Reminder | Waypoints/previews for stun spots and stun timing reminders. | IQ, Phantom Addons |
| Block Pickobulus & Useless Perks / Shop Cleaner | Blocks useless Kuudra perks (Steady Hands, Bomberman, etc.) and prevents bad Pickobulus uses. | IQ, Phantom Addons, Odin, NoFrills |
| Shop Keybinds & Middle Click Shop | Keybinds and middle-click shortcuts for the Kuudra perk shop. | Phantom Addons |
| Kuudra HP Bossbar & Health Display | Color-coded Kuudra HP/percentage HUD and boss health calculator. | IQ, Phantom Addons, Odin, NoFrills |
| Kuudra Hitbox / ESP / Predicted Outline | Draws Kuudra's hitbox/outline through walls and distance readout. | IQ, Phantom Addons, NoFrills |
| Kuudra Direction Alert / HUD | Large color-coded indicator showing which side Kuudra spawns/faces. | IQ, Phantom Addons |
| Right Peak Block Highlight | Highlights the optimal right-peek block in boss phase. | Phantom Addons |
| Danger Zone ("JUMP!") Alert | Visual and audio warning when standing on danger terracotta in boss phase. | IQ |
| Boss Jump Blocker & Atomsplit Blocker | Prevents accidental jumps or wrong weapon swaps during boss phase. | Phantom Addons |
| Cannon Hitboxes & Cannon Auto Close | Renders cannon hitboxes and automatically closes cannon GUI when appropriate. | Phantom Addons |
| Rend / Backbone Tracker, Damage Alert & Attribution | Tracks Rend damage, Backbone progress bar, timing, and attributes Rend pulls. | IQ, Phantom Addons |
| Bonemerang Timing Assist | Hitbox outline and timing assist for Bonemerang hits. | Phantom Addons |
| Mana Drain Notify & Tracker | Tracks and announces Mana Drain stacks/casts. | IQ, Phantom Addons |
| Ichor Pool Waypoint & Radius | Renders Ichor Pool placement waypoint and active effect radius. | IQ, Phantom Addons |
| Hollow Wand / Ability Announce | Announces casts of Spirit Spark, Hollowed Rush, Raging Wind, Ichor Pool, and Mana Drain. | IQ, Phantom Addons |
| Fire Veil Overlay | Shows Fire Veil Wand active ring/timer overlay. | IQ, Phantom Addons |
| Eaten Timer, Mount Timer & Solo Detector | Displays eaten/stomach timer, mount timer, and detects solo boss attempts. | IQ, Phantom Addons |
| Fast DPS Warning & DPS / Skip Waypoints | Warns for fast DPS phase and shows individual DPS/skip waypoints. | IQ, Phantom Addons |
| Lucky Build & Anky Tick Timer | Tracks Lucky Build bonus and Kuudra tick timing. | IQ, Devonian |
| Hide Kuudra Damage Title / Boss Bar / Mob Scale | Hides distracting Kuudra damage titles/boss bars and adjusts Kuudra mob scale. | IQ, Phantom Addons |
| Kuudra Split Timer & Phase PBs | Tracks per-phase Kuudra splits, pace, and personal bests. | IQ, Phantom Addons, Odin |
| Kuudra Profit Tracker & Chest Value | Tracks run/hourly Kuudra profit (keys, books, essence, pet bonus) and reward chest value. | IQ, Phantom Addons, Odin, NoFrills |
| Chest Counter Tracker (60-cap) & Tab Sync | Tracks progress toward the 60-chest cap with party reminders and Croesus/tab sync. | IQ, Phantom Addons |
| Vesuvius Solver | Highlights/solves Vesuvius reward menu interactions. | NoFrills |
| Kuudra Phase & Misc Notifications | Alerts for supplies done, build started/done, cannonball bought, SOS, and ichor used. | IQ, Phantom Addons |
| Tux Warning | Warns when wearing Tuxedo / risky Kuudra setups. | Phantom Addons |
| Lava Teleport Blocker & Menu Slot Blocker | Blocks accidental SkyBlock menu clicks or lava teleports during runs. | Phantom Addons |
| Kuudra Auto GFS / Arrow Poisons | Automatically refills Twilight/Toxic arrow poisons from sacks. | Phantom Addons |
| Kuudra Auto-Kick / Shitter List | Checks Kuudra talisman/profile stats and auto-kicks blacklisted players. | Phantom Addons |
| Archfiend Helmet Tracker | Tracks Archfiend Helmet bonus stats/uptime in Kuudra. | IQ |

---

## 3. Slayers

| Feature | Description | Mods |
| --- | --- | --- |
| Slayer Spawn & Kill Timers / Health HUD | Displays boss spawn time, kill time, boss HP hologram, and slayer stats HUD. | Devonian, NoFrills |
| Slayer Spawn & Miniboss Alerts | Alerts when a slayer boss or miniboss spawns. | NoFrills |
| Slayer Boss & Miniboss Highlight | Highlights active slayer bosses and minibosses. | Phantom Addons, NoFrills |
| Enderman Laser Prediction | Predicts Enderman Voidgloom laser beam positions. | Phantom Addons |
| Enderman Beacon Tracer | Draws a tracer to thrown Voidgloom Yang Glyph beacons. | NoFrills |
| Blaze Pillar Alert | Alerts when Blaze Inferno Demonlord Fire Pillars appear. | NoFrills |
| Blaze Attunement / Auto Dagger & HUD | Displays Hellion shield attunement, dagger HUD, and suppresses attunement spam *(flag: AutoBlazeDagger disallowed on Hypixel)*. | Noamm, NoFrills |
| Vampire Chalice Highlight | Highlights Bloodfiend Riftstalker Chalice drops. | NoFrills |
| T5 Wolf Chief Solver | Identifies and highlights the correct Tier V Sven Wolf Chief (can hide fake chiefs). | Phantom Addons |
| Egg Hits Display & No Boss Particles | Shows hit counters on egg/hitshield phases and hides noisy slayer boss particles. | NoFrills |

---

## 4. Mining & The End

| Feature | Description | Mods |
| --- | --- | --- |
| Nucleus Route Helper | Solves and renders optimal Crystal Nucleus run routes using voxel pathfinding. | Phantom Addons |
| Pickaxe Ability Timer / Alert | Tracks pickaxe ability cooldown and alerts when ready. | NoFrills |
| Commission Highlight | Highlights completed/relevant commissions in the menu. | NoFrills |
| Corpse Highlight | Highlights Glacite Mineshaft corpses. | NoFrills |
| Glacite Mineshaft Announce & Tracer | Announces discovered mineshafts and traces to exit/important locations. | NoFrills |
| End Node Highlight | Highlights glowing mining nodes in The End. | NoFrills |
| Scatha Mining Helper | Alerts/utilities for Scatha & Worm spawns in Crystal Hollows. | NoFrills |
| Mining Desync / Break Reset / No Shaft Cancel / Coating Particles | Fixes gemstone desync, block-break resets, shaft cancels, and hides coating particles. | NoFrills |
| Endstone Protector (Golem) Tracker | Golem waypoint, spawn timer, DPS meter, loot quality tracker, stage 5 sound, and eyes placed HUD. | Devonian |

---

## 5. Fishing

| Feature | Description | Mods |
| --- | --- | --- |
| Rare Sea Creature Highlight & Alert | Highlights profitable/rare sea creatures and alerts you or party chat. | NoFrills |
| Sea Creature & Bait Sack HUD | Shows nearby sea creature count and Bait Sack contents. | NoFrills |
| Hotspot Radar Solver | Triangulates Fishing Hotspot locations from Hotspot Radar. | NoFrills |
| Fishing Bobber Timer & Predicted Bobber | Shows bobber catch hologram timer, bobber age, and predicted landing spot. | Phantom Addons, NoFrills |
| Legacy Rod Physics & Lava Bobber Fix | Restores 1.8.9 fishing rod physics and fixes bobber rendering/behavior in lava. | IQ, Phantom Addons |
| Fishing Cast Sound Fix | Adjusts/fixes fishing cast audio triggers. | IQ |

---

## 6. Hunting & Foraging

| Feature | Description | Mods |
| --- | --- | --- |
| Shard Tracker & HUD | Tracks collected attribute shards and displays progress on HUD. | NoFrills |
| Invisibug, Cinderbat & Elusive Highlight | Highlights Invisibugs, Cinderbats, and elusive hunting mobs. | NoFrills |
| Fusion Machine Keybinds | Adds quick keybinds for the Fusion Machine GUI. | NoFrills |
| Lasso Alert | Plays a sound when a lassoed mob is ready to reel in. | NoFrills |
| Huntaxe Lock | Requires double right-click to open the Huntaxe GUI. | NoFrills |
| Honeycomb Timer | Timers, beacons, and chat reminders for Pots of Honeycomb on trees. | NoFrills |
| Foraging Beacon Tuning Solver | Solves the beacon tuning minigame on foraging islands. | NoFrills |
| Instant Underwater Fog | Instantly clears thick underwater fog while hunting/foraging. | NoFrills |
| Trevor Helper | Helper highlights/tracking for Trevor the Trapper quests. | Noamm |
| No Tree Animation | Disables distracting tree-chopping animations. | NoFrills |

---

## 7. Farming & Garden

| Feature | Description | Mods |
| --- | --- | --- |
| Garden & Pests Display | Shows Garden status, pest counts, cooldowns, and bonus HUD info. | Devonian |
| Pest Drop & Kill Trackers | Tracks pest kills and loot drops. | Devonian |
| Visitor Profit Display | Computes estimated profit/cost for Garden Visitors. | Devonian |
| Crop Fever & Growth Stage Timers | Displays Crop Fever timer and crop growth stage countdowns. | Devonian |
| Plot Borders | Renders Garden plot boundary lines. | NoFrills |
| Glowing Mushroom, Phantomleaf & Vacuum Solvers | Highlights glowing mushrooms, Phantomleaf solutions, and vacuum targets. | NoFrills |
| Watering Helper | Highlights crops needing watering. | NoFrills |
| Mouse Lock (Farming) | Locks camera pitch/yaw for straight farming lanes. | NoFrills |

---

## 8. Inventory, Items & Economy

| Feature | Description | Mods |
| --- | --- | --- |
| In-Game Profile Viewer (`/pv`) | Full SkyBlock profile viewer with networth, gear, skills, sacks, museum, pets, missing accessories, and chat name links. | Phantom Addons |
| Wardrobe, Loadout & Equipment Keybinds | Bind wardrobe slots, SkyBlock loadouts, equipment, and pets directly to hotkeys (with auto-close option). | IQ, Phantom Addons, Odin, Devonian, Noamm, NoFrills |
| Prevent Closing Loadout Menu | Prevents accidentally closing the loadout menu early. | IQ, Phantom Addons |
| Slot Binding & Hotbar Swap | Binds container/inventory slots directly to hotbar keys for quick swaps. | Phantom Addons, Odin, Devonian, Noamm, NoFrills |
| Slot Locking & Item Protection | Prevents dropping, selling, or clicking locked/starred/valuable items. | Devonian, Noamm, NoFrills |
| Limit Dropping Items / Hotbar Drop Guard | Limits dropping trash or hotbar items before runs start. | Devonian |
| Prevent Placing Weapons & Skulls | Stops accidental placement of SkyBlock weapons, player heads, or skulls. | Phantom Addons, Devonian, Noamm |
| Block Close Items in Menus | Prevents accidentally hitting close buttons in important menus. | Phantom Addons |
| Storage Overlay | Displays all backpack/ender chest pages in a single unified overlay. | Noamm |
| Inventory Search Bar | Adds a search box that highlights/dims matching container items. | Devonian, Noamm |
| Inventory Buttons | Adds customizable shortcut buttons around inventory GUIs. | NoFrills |
| GUI Keybinds & Middle Click Override | Adds keyboard navigation and middle-click fixes/overrides for SkyBlock menus. | Devonian, NoFrills |
| No Cursor Reset | Keeps mouse cursor position stable when switching between container screens. | Odin, Devonian, NoFrills |
| Item Rarity Background & Quality Overlay | Draws colored rarity backgrounds and quality badges behind inventory slots. | Devonian, Noamm |
| Enchantment Colors & Abbreviations | Recolors/abbreviates enchantment lore lines and hides vanilla enchants. | Devonian, Noamm |
| Scrollable Tooltips & Tooltip Scale | Scrolls long tooltips and lets you rescale tooltips. | Devonian, NoFrills |
| Item Tooltips (Value, Age, Pet XP, Armor Hex, Gear Score, Dungeon Stats, Stacking Enchants) | Appends estimated price, price tooltips, age, Pet XP, dyed hex color, stacking enchant progress, and dungeon stats to tooltips. | Devonian, Noamm, NoFrills |
| Auction Price Input | Replaces sign UI with a text box for AH prices, including undercut mode. | Noamm |
| Bazaar Overlay & Cancel Order Helper | Adds overlays and quick-cancel helpers to Bazaar menus. | Devonian |
| Highlight Sellable Items | Highlights NPC/bazaar sellable items inside inventory. | Devonian |
| Book Combine / Anvil Helper | Highlights enchanted books that can safely be combined at an anvil. | Devonian, NoFrills |
| Recipe Lookup Keybind | Looks up recipes for the hovered item with a keybind. | NoFrills |
| Active Pet Highlight & Custom Pet Menu | Highlights your currently active pet in the Pets menu and enhances Pet Menu display. | Devonian, Noamm, NoFrills |
| Bestiary & Favorite Abiphone Helpers | Highlights entries in Bestiary and pins favorite Abiphone contacts. | Devonian |
| Inventory History Log | Logs changes to inventory contents over time. | Devonian |
| Old Master Star & Stars Stack Size | Displays master/upgrade star counts visually on item stacks. | Devonian |
| New Year Cake Numbers | Shows SkyBlock year numbers directly on cakes in the Cake Bag. | Noamm |
| Pearl Refill Hotkey | Hotkey to refill Ender Pearls (up to 16) from sacks. | Phantom Addons, NoFrills |
| Item Count Fix & Confirm Screen Skip | Fixes item count display glitches and skips unnecessary confirmation screens. | NoFrills |

---

## 9. Chat, Party & Commands

| Feature | Description | Mods |
| --- | --- | --- |
| Party Commands (`!warp`, `!pt`, `!t1`-`!t5`, `!dt`, `!ping`, `!tps`, etc.) | Responds to `!` commands in party chat for warping, transferring, kicking, queuing, stats, and downtime. | IQ, Phantom Addons, Odin, Devonian, Noamm, NoFrills |
| Party Join Sound | Plays a sound when players join your party. | IQ |
| Command Shortcuts / Aliases & Keybinds | Custom command aliases, shortcuts, and hotkey-bound commands. | Odin, Devonian, Noamm, NoFrills |
| Fix Capitalized Commands | Fixes commands typed with capital letters so Hypixel accepts them. | Phantom Addons |
| Copy Chat / Peek Chat / Command Tooltip | `Ctrl+Click` to copy chat, keybind to peek chat, and hover tooltip revealing click commands. | Devonian, Noamm, NoFrills |
| Chat Rules / Cancel / Hider / Emotes / Compact Chat | Filters spam, hides empty messages/tags, stacks duplicate lines, replaces emotes, and adds custom chat rules. | Devonian, Noamm, NoFrills |
| Chat Waypoints | Detects coordinates posted in chat and renders temporary world waypoints. | Devonian, NoFrills |
| Remove Chat Limit & Disable Auto-Scroll | Expands chat history limit and stops chat from snapping down while reading. | Devonian |
| Visual Words / Text Replacer | Replaces text strings visually across chat, HUD, or UI. | Phantom Addons, Noamm |
| Party HUD & Chat Cards | Displays party members on a HUD and shares Kuudra/Dungeon summary chat cards. | Phantom Addons, Noamm |
| Block List (Client-Side Ignore) | Client-side player block list independent of Hypixel's ignore cap. | NoFrills |
| Streamer Mode | Replaces your nick, hides lobby ID, and masks player names while streaming. | NoFrills |
| Auto Requeue | Automatically requeues the next Dungeons or Kuudra run when finished. | IQ, Phantom Addons, Odin, Devonian, Noamm, NoFrills |
| Auto Tip | Automatically executes `/tipall` on a 15-minute interval. | NoFrills |
| Limbo / Kicked Cooldown Alert & Previous Lobby | Alerts on Limbo/kicks, shows SkyBlock rejoin cooldown, and tracks previous lobby. | IQ, Phantom Addons, Devonian, Noamm, NoFrills |
| Log Search | Searches chat/game logs in-game. | Devonian |

---

## 10. Waypoints, Navigation & Abilities

| Feature | Description | Mods |
| --- | --- | --- |
| General & Temporary Waypoints | Create, share, manage, and render custom area-based or temporary world waypoints. | IQ, Odin, Devonian |
| Etherwarp Overlay & Sound | Raycasts and highlights the target Etherwarp block (with fail reason and custom sound). | Phantom Addons, Odin, Devonian, Noamm, NoFrills |
| Gyro Wand Helper | Renders targeting circle/range preview for Gyrokinesis Wand. | Odin, Noamm |
| Ragnarock Helper | Tracks Ragnarock Axe cast timing/buff windows. | Odin, Noamm |
| Tactical Insertion Timer | Displays a 3-second visual countdown after using Tactical Insertion. | Noamm |
| Spring Boots Progress | Shows charge progress for Spring Boots jumps. | Odin, Devonian, Noamm |
| Ability Cooldowns HUD | Groups and tracks weapon, armor, and pet ability cooldowns on customizable HUDs. | Phantom Addons |
| Arrow Tracker & Arrow Poison Display | Tracks arrows remaining in quiver and active arrow poison type/count. | IQ, Odin, Devonian, Noamm, NoFrills |
| Deployables Tracker | Shows remaining duration/status of placed Flux/Orbs/Flare deployables. | Devonian |
| Hub Map | Mini-map overlay for the SkyBlock Hub. | Noamm |

---

## 11. Visuals, Hiders & Cosmetics

| Feature | Description | Mods |
| --- | --- | --- |
| Lava & Water Texture Customization / Lava-to-Water | Recolors, adjusts transparency, or replaces lava textures with water. | Phantom Addons, Noamm |
| Held Item Animations / Viewmodel / Scale | Customizes held item swing animation, position, rotation, and scale. | Phantom Addons, Devonian, Noamm, NoFrills |
| Dropped Item Scale & Highlight | Resizes items on the ground and highlights/boxes dropped items. | Devonian, NoFrills |
| Player Size / Opacity & Hide Players | Scales players, adjusts nearby player opacity, or hides players completely. | Phantom Addons, Odin, Devonian, Noamm |
| Block Overlay | Customizes the block selection outline/fill overlay. | Devonian, Noamm |
| Fullbright & Dark Mode / Time Changer | Full brightness, dark GUI/world mode, and custom client-side time of day. | Devonian, Noamm, NoFrills |
| Zoom Keybind | Smooth camera zoom toggle/hold keybind. | Devonian |
| Camera Tweaks (No Selfie / Front View / Riding Fix / No Hurt Cam) | Removes front-facing F5 perspective, hurt-cam shake, and fixes riding camera. | Odin, Devonian, Noamm, NoFrills |
| Lower / Force Nametags & Hide Mob Nametags | Lowers nametags, forces invisible/sneaking nametags visible, or hides clutter nametags. | IQ, Devonian, Noamm, NoFrills |
| Particle & Render Hiders | Hides damage splashes, fire overlay, entity fire, explosions, falling blocks, lightning, arrows, hearts, vignette, boss bars, useless armor stands, and potions. | IQ, Phantom Addons, Devonian, Noamm, NoFrills |
| Disable World Loading Screen | Removes/skips the terrain loading screen between server transfers. | Devonian, NoFrills |
| Disable Vanilla Armor / Offhand Slot | Hides vanilla armor bar or offhand slot icon. | Devonian |
| Arrow Hitboxes | Renders custom hitboxes around arrows. | Devonian |
| Custom Sounds & Sound Blocker / Manager | Per-sound mute/volume controls, custom Hype/Bonzo/Witherborn sounds, arrow hit sound, and mono audio. | Phantom Addons, Devonian, Noamm, NoFrills |
| Legacy Textures & Old Symbols | Restores pre-0.26 item models and legacy SkyBlock symbols. | Devonian, NoFrills |
| Cosmetics (Halo, Wings, Badges, Donator Names, Name Gradients) | Optional visual cosmetics, supporter badges, and styled player names. | Phantom Addons, Noamm |

---

## 12. HUDs, Trackers & Stats

| Feature | Description | Mods |
| --- | --- | --- |
| ClickGUI & HUD Editor (Scale, Grid, Favourites) | In-game config menu and drag-and-drop HUD layout editor with snapping and scaling. | IQ, Phantom Addons, Odin, Devonian, Noamm, NoFrills |
| FPS, TPS, Ping, Lag Meter, Clock & World Day/Age | Live client/server performance readouts, system clock, and world day/age. | Odin, Devonian, Noamm, NoFrills |
| Armor, Equipment & Inventory HUD | Displays worn armor, equipment, or full inventory on screen. | Devonian, NoFrills |
| Selected Item Name & Active Pet HUD | Shows currently held item name and active pet name on HUD. | Devonian, Noamm, NoFrills |
| Speed & Accurate Absorption HUD | Tracks player movement speed and accurate absorption hearts. | Devonian |
| Scoreboard Customization & Boss Bar Health | Replaces, simplifies, or hides the Hypixel scoreboard and enhances boss bars. | Devonian, Noamm |
| Quiver & Queue Cooldown HUD | Tracks quiver arrows and instance queue cooldown timers. | Odin, Devonian, NoFrills |
| Skill Tracker HUD | Measures skill EXP gained per session and EXP/hour. | NoFrills |
| Spotify / Music Display | Shows currently playing Spotify track on HUD. | Devonian |
| Custom Title Container | Replaces/moves vanilla screen titles into a customizable HUD container. | Devonian, NoFrills |
| Discord Rich Presence (RPC) | Displays current SkyBlock activity in Discord status. | IQ |

---

## 13. Tweaks, Physics & Performance

| Feature | Description | Mods |
| --- | --- | --- |
| Auto Sprint | Automatically keeps sprint active while moving. | Phantom Addons, Odin, Noamm, NoFrills |
| Instant Sneak & Eye Height Fix / Crouch Height | Removes modern sneak/swim transition and reverts eye height to 1.8.9 levels. | Devonian, NoFrills |
| Double Use / Double Animation / Middle Click / Disconnect Fix | Fixes modern Minecraft client glitches on Hypixel (double-use, animation glitches, disconnects). | Devonian, NoFrills |
| No Pearl Cooldown | Removes client-side visual pearl cooldown mismatch. | NoFrills |
| Hotbar Scroll Lock | Stops hotbar scrolling from wrapping slot 9↔1. | NoFrills |
| Render Optimizer & Unfocused Tweaks | Reduces rendering overhead and lowers CPU/GPU usage when tabbed out. | Odin, Noamm, NoFrills |
| Zero-Ping Camera / Snappy Tappy / PvP Blink / Timer | Movement/camera/input tweaks *(check Hypixel rules — PvP Blink / Timer / Zero-Ping tweaks carry ban risk)*. | Noamm |
| Update Checker & Auto-Update / Auto-Save | Checks for newer mod releases on startup and auto-saves config changes. | IQ, Phantom Addons, Devonian, Noamm, NoFrills |
| WebSocket / Remote Sync | Optional shared data/leaderboard/feature sync over WebSocket. | Devonian, Noamm |

---

## 14. Solvers & Events

| Feature | Description | Mods |
| --- | --- | --- |
| Experimentation Table Solver | Solves Chronomatron, Ultrasequencer, and Superpairs with wrong-click blocking. | Devonian, NoFrills |
| Diana Burrow Solver & Trackers | Guesses burrow spots with Ancestral Spade, highlights burrows, and tracks Diana mobs/drops. | Devonian, NoFrills |
| Hoppity / Chocolate Factory Helper | Helps track Hoppity eggs and Chocolate Factory upgrades/rabbits. | Devonian |
| Spooky Chest Highlight | Highlights trick-or-treat chests during the Spooky Festival. | NoFrills |
| Calendar Event Dates | Calculates exact real-world start dates for SkyBlock calendar events. | NoFrills |
| Century Cake & Lotus Pity Displays | Tracks active Century Cake buffs and Lotus pity counters. | Devonian |
| Safari Unique Tracker | Tracks unique Safari discoveries. | Devonian |
