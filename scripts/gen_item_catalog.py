#!/usr/bin/env python3
"""Generate src/features/skyblock/item_catalog_data.rs from NotEnoughUpdates-REPO zip.

Data source: NotEnoughUpdates-REPO (MIT License)
https://github.com/NotEnoughUpdates/NotEnoughUpdates-REPO
"""

from __future__ import annotations

import base64
import json
import re
import sys
import zipfile
from pathlib import Path

DEFAULT_ZIP = Path(
    r"C:\Users\Admin\AppData\Roaming\PrismLauncher\instances\dungeon 26.3\minecraft\config\feet\neu-repo\repo.zip"
)
DEFAULT_OUT = Path("src/features/skyblock/item_catalog_data.rs")

MODEL_RE = re.compile(r'ItemModel:"([a-z0-9_.-]+):([a-z0-9_./-]+)"')
TEX_RE = re.compile(r'Value:"([A-Za-z0-9+/=]+)"')
URL_RE = re.compile(r"https?://textures\.minecraft\.net/texture/([0-9a-fA-F]+)")
COLOR_RE = re.compile(r"color:(\d+)")
STRIP_SEC_RE = re.compile(r"§.")

COLORS = [
    "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
]
DYES = [
    "ink_sac", "red_dye", "green_dye", "cocoa_beans", "lapis_lazuli", "purple_dye",
    "cyan_dye", "light_gray_dye", "gray_dye", "pink_dye", "lime_dye", "yellow_dye",
    "light_blue_dye", "magenta_dye", "orange_dye", "bone_meal",
]
FLOWERS = [
    "poppy", "blue_orchid", "allium", "azure_bluet", "red_tulip",
    "orange_tulip", "white_tulip", "pink_tulip", "oxeye_daisy",
]
WOOD_TYPES = ["oak", "spruce", "birch", "jungle", "acacia", "dark_oak"]
FISH = ["cod", "salmon", "tropical_fish", "pufferfish"]
DOUBLE_PLANTS = ["sunflower", "lilac", "tall_grass", "large_fern", "rose_bush", "peony"]
STONE_BRICKS = ["stone_bricks", "mossy_stone_bricks", "cracked_stone_bricks", "chiseled_stone_bricks"]
STONE_VARIANTS = [
    "stone", "granite", "polished_granite", "diorite", "polished_diorite", "andesite", "polished_andesite",
]
DIRT_VARIANTS = ["dirt", "coarse_dirt", "podzol"]
SAND_VARIANTS = ["sand", "red_sand"]
SANDSTONE_VARIANTS = ["sandstone", "chiseled_sandstone", "cut_sandstone"]
RED_SANDSTONE_VARIANTS = ["red_sandstone", "chiseled_red_sandstone", "cut_red_sandstone"]
QUARTZ_VARIANTS = ["quartz_block", "chiseled_quartz_block", "quartz_pillar"]
PRISMARINE_VARIANTS = ["prismarine", "prismarine_bricks", "dark_prismarine"]
SPONGE_VARIANTS = ["sponge", "wet_sponge"]
TALLGRASS_VARIANTS = ["dead_bush", "short_grass", "fern"]
COAL_VARIANTS = ["coal", "charcoal"]
GOLDEN_APPLE_VARIANTS = ["golden_apple", "enchanted_golden_apple"]
MONSTER_EGG_VARIANTS = [
    "infested_stone", "infested_cobblestone", "infested_stone_bricks",
    "infested_mossy_stone_bricks", "infested_cracked_stone_bricks", "infested_chiseled_stone_bricks",
]
STONE_SLAB_VARIANTS = [
    "smooth_stone_slab", "sandstone_slab", "oak_slab", "cobblestone_slab",
    "brick_slab", "stone_brick_slab", "nether_brick_slab", "quartz_slab",
]
RECORD_MAP = {
    "record_13": "music_disc_13",
    "record_cat": "music_disc_cat",
    "record_blocks": "music_disc_blocks",
    "record_chirp": "music_disc_chirp",
    "record_far": "music_disc_far",
    "record_mall": "music_disc_mall",
    "record_mellohi": "music_disc_mellohi",
    "record_stal": "music_disc_stal",
    "record_strad": "music_disc_strad",
    "record_ward": "music_disc_ward",
    "record_11": "music_disc_11",
    "record_wait": "music_disc_wait",
}
SIMPLE_RENAMES = {
    "yellow_flower": "dandelion",
    "spawn_egg": "pig_spawn_egg",
    "golden_horse_armor": "golden_horse_armor",
    "melon": "melon_slice",
    "reeds": "sugar_cane",
    "speckled_melon": "glistering_melon_slice",
    "firework_charge": "firework_star",
    "fireworks": "firework_rocket",
    "lit_pumpkin": "jack_o_lantern",
    "web": "cobweb",
    "bed": "red_bed",
    "boat": "oak_boat",
    "sign": "oak_sign",
    "fence": "oak_fence",
    "fence_gate": "oak_fence_gate",
    "wooden_door": "oak_door",
    "trapdoor": "oak_trapdoor",
    "wooden_button": "oak_button",
    "wooden_pressure_plate": "oak_pressure_plate",
    "waterlily": "lily_pad",
    "melon_block": "melon",
    "brick_block": "bricks",
    "quartz_ore": "nether_quartz_ore",
    "slime": "slime_block",
    "snow_layer": "snow",
    "snow": "snow_block",
    "hardened_clay": "terracotta",
    "golden_rail": "powered_rail",
    "noteblock": "note_block",
    "mob_spawner": "spawner",
    "ender_eye": "eye_of_ender",
    "empty_map": "map",
    "filled_map": "filled_map",
    "netherbrick": "nether_brick",
    "nether_brick_fence": "nether_brick_fence",
    "gold_sword": "golden_sword",
    "gold_shovel": "golden_shovel",
    "gold_pickaxe": "golden_pickaxe",
    "gold_axe": "golden_axe",
    "gold_hoe": "golden_hoe",
    "gold_helmet": "golden_helmet",
    "gold_chestplate": "golden_chestplate",
    "gold_leggings": "golden_leggings",
    "gold_boots": "golden_boots",
    "gold_spade": "golden_shovel",
    "iron_spade": "iron_shovel",
    "diamond_spade": "diamond_shovel",
    "stone_spade": "stone_shovel",
    "wooden_spade": "wooden_shovel",
    "wood_sword": "wooden_sword",
    "wood_shovel": "wooden_shovel",
    "wood_pickaxe": "wooden_pickaxe",
    "wood_axe": "wooden_axe",
    "wood_hoe": "wooden_hoe",
    "wood_spade": "wooden_shovel",
    "redstone_torch_on": "redstone_torch",
    "unlit_redstone_torch": "redstone_torch",
    "lit_furnace": "furnace",
    "lit_redstone_ore": "redstone_ore",
    "lit_redstone_lamp": "redstone_lamp",
    "piston_extension": "piston",
    "sticky_piston": "sticky_piston",
    "standing_sign": "oak_sign",
    "wall_sign": "oak_sign",
    "reeds_block": "sugar_cane",
    "mycelium": "mycelium",
    "grass": "grass_block",
    "portal": "nether_portal",
    "end_portal": "end_portal_frame",
    "cobblestone_wall": "cobblestone_wall",
    "skull": "player_head",
    "nether_wart": "nether_wart",
    "double_stone_slab": "smooth_stone",
    "double_wooden_slab": "oak_planks",
    "chest_minecart": "chest_minecart",
    "tnt_minecart": "tnt_minecart",
    "hopper_minecart": "hopper_minecart",
    "furnace_minecart": "furnace_minecart",
    "command_block_minecart": "command_block_minecart",
    "red_mushroom_block": "red_mushroom_block",
    "brown_mushroom_block": "brown_mushroom_block",
    "iron_bars": "iron_bars",
    "glass_pane": "glass_pane",
    "flower_pot": "flower_pot",
    "skull_item": "player_head",
    "silver_glazed_terracotta": "light_gray_glazed_terracotta",
    "silver_shulker_box": "light_gray_shulker_box",
    "magma": "magma_block",
    "bone_block": "bone_block",
    "observer": "observer",
    "end_bricks": "end_stone_bricks",
    "end_rod": "end_rod",
    "chorus_plant": "chorus_fruit",
    "totem": "totem_of_undying",
    "knowledge_book": "knowledge_book",
    "dragon_breath": "dragon_breath",
    "lingering_potion": "lingering_potion",
    "splash_potion": "splash_potion",
    "tipped_arrow": "tipped_arrow",
    "spectral_arrow": "spectral_arrow",
    "elytra": "elytra",
    "enchanted_book": "enchanted_book",
    "writable_book": "writable_book",
    "written_book": "written_book",
    "cooked_porkchop": "cooked_porkchop",
    "raw_porkchop": "porkchop",
    "cooked_beef": "cooked_beef",
    "raw_beef": "beef",
    "cooked_chicken": "cooked_chicken",
    "raw_chicken": "chicken",
    "mutton": "mutton",
    "cooked_mutton": "cooked_mutton",
    "rabbit": "rabbit",
    "cooked_rabbit": "cooked_rabbit",
    "rabbit_stew": "rabbit_stew",
    "mushroom_stew": "mushroom_stew",
    "beetroot_soup": "beetroot_soup",
    "carrot_on_a_stick": "carrot_on_a_stick",
    "boat_spruce": "spruce_boat",
    "boat_birch": "birch_boat",
    "boat_jungle": "jungle_boat",
    "boat_acacia": "acacia_boat",
    "boat_dark_oak": "dark_oak_boat",
    "spruce_door": "spruce_door",
    "birch_door": "birch_door",
    "jungle_door": "jungle_door",
    "acacia_door": "acacia_door",
    "dark_oak_door": "dark_oak_door",
    "spruce_fence": "spruce_fence",
    "birch_fence": "birch_fence",
    "jungle_fence": "jungle_fence",
    "acacia_fence": "acacia_fence",
    "dark_oak_fence": "dark_oak_fence",
    "spruce_fence_gate": "spruce_fence_gate",
    "birch_fence_gate": "birch_fence_gate",
    "jungle_fence_gate": "jungle_fence_gate",
    "acacia_fence_gate": "acacia_fence_gate",
    "dark_oak_fence_gate": "dark_oak_fence_gate",
    "golden_carrot": "golden_carrot",
    "apple": "apple",
    "coal_block": "coal_block",
    "iron_block": "iron_block",
    "gold_block": "gold_block",
    "diamond_block": "diamond_block",
    "emerald_block": "emerald_block",
    "lapis_block": "lapis_block",
    "redstone_block": "redstone_block",
    "stone_stairs": "cobblestone_stairs",
    "brick_stairs": "brick_stairs",
    "stone_brick_stairs": "stone_brick_stairs",
    "nether_brick_stairs": "nether_brick_stairs",
    "sandstone_stairs": "sandstone_stairs",
    "quartz_stairs": "quartz_stairs",
    "red_sandstone_stairs": "red_sandstone_stairs",
    "oak_stairs": "oak_stairs",
    "spruce_stairs": "spruce_stairs",
    "birch_stairs": "birch_stairs",
    "jungle_stairs": "jungle_stairs",
    "acacia_stairs": "acacia_stairs",
    "dark_oak_stairs": "dark_oak_stairs",
    "purpur_stairs": "purpur_stairs",
    "iron_horse_armor": "iron_horse_armor",
    "diamond_horse_armor": "diamond_horse_armor",
    "leather_horse_armor": "leather_horse_armor",
    "nether_star": "nether_star",
    "name_tag": "name_tag",
    "lead": "lead",
    "saddle": "saddle",
    "minecart": "minecart",
    "bucket": "bucket",
    "water_bucket": "water_bucket",
    "lava_bucket": "lava_bucket",
    "milk_bucket": "milk_bucket",
    "redstone": "redstone",
    "glowstone_dust": "glowstone_dust",
    "blaze_rod": "blaze_rod",
    "blaze_powder": "blaze_powder",
    "ghast_tear": "ghast_tear",
    "magma_cream": "magma_cream",
    "ender_pearl": "ender_pearl",
    "slime_ball": "slime_ball",
    "prismarine_shard": "prismarine_shard",
    "prismarine_crystals": "prismarine_crystals",
    "shulker_shell": "shulker_shell",
    "gold_nugget": "gold_nugget",
    "iron_nugget": "iron_nugget",
    "gold_ingot": "gold_ingot",
    "iron_ingot": "iron_ingot",
    "flint_and_steel": "flint_and_steel",
    "fishing_rod": "fishing_rod",
    "compass": "compass",
    "clock": "clock",
    "shears": "shears",
    "experience_bottle": "experience_bottle",
    "spawn_egg": "pig_spawn_egg",
    "mob_spawner": "spawner",
}

def _pick(lst: list[str], idx: int, default: str | None = None) -> str:
    if 0 <= idx < len(lst):
        return lst[idx]
    return default if default is not None else lst[0]


def map_legacy_item(item_id: str, damage: int) -> str:
    name = item_id.removeprefix("minecraft:")
    color = _pick(COLORS, damage, "white")
    if name == "skull":
        if damage == 0:
            return "skeleton_skull"
        if damage == 1:
            return "wither_skeleton_skull"
        if damage == 2:
            return "zombie_head"
        if damage == 3:
            return "player_head"
        if damage == 4:
            return "creeper_head"
        if damage == 5:
            return "dragon_head"
        return "skeleton_skull"
    if name == "dye":
        return _pick(DYES, damage, "ink_sac")
    if name == "wool":
        return f"{color}_wool"
    if name == "stained_glass":
        return f"{color}_stained_glass"
    if name == "stained_glass_pane":
        return f"{color}_stained_glass_pane"
    if name == "stained_hardened_clay":
        return f"{color}_terracotta"
    if name == "carpet":
        return f"{color}_carpet"
    if name == "banner":
        return f"{_pick(COLORS, 15 - damage, 'white')}_banner"
    if name == "concrete":
        return f"{color}_concrete"
    if name == "concrete_powder":
        return f"{color}_concrete_powder"
    if name == "fish":
        return _pick(FISH, damage, "cod")
    if name == "cooked_fish":
        return "cooked_salmon" if damage == 1 else "cooked_cod"
    if name == "red_flower":
        return _pick(FLOWERS, damage, "poppy")
    if name == "double_plant":
        return _pick(DOUBLE_PLANTS, damage, "sunflower")
    if name == "tallgrass":
        return _pick(TALLGRASS_VARIANTS, damage, "short_grass")
    if name == "log":
        return f"{_pick(WOOD_TYPES[:4], damage, 'oak')}_log"
    if name == "log2":
        return "dark_oak_log" if damage == 1 else "acacia_log"
    if name == "planks":
        return f"{_pick(WOOD_TYPES, damage, 'oak')}_planks"
    if name == "sapling":
        return f"{_pick(WOOD_TYPES, damage, 'oak')}_sapling"
    if name == "leaves":
        return f"{_pick(WOOD_TYPES[:4], damage, 'oak')}_leaves"
    if name == "leaves2":
        return "dark_oak_leaves" if damage == 1 else "acacia_leaves"
    if name == "wooden_slab":
        return f"{_pick(WOOD_TYPES, damage, 'oak')}_slab"
    if name == "stone_slab":
        return _pick(STONE_SLAB_VARIANTS, damage, "smooth_stone_slab")
    if name == "stonebrick":
        return _pick(STONE_BRICKS, damage, "stone_bricks")
    if name == "stone":
        return _pick(STONE_VARIANTS, damage, "stone")
    if name == "dirt":
        return _pick(DIRT_VARIANTS, damage, "dirt")
    if name == "sand":
        return _pick(SAND_VARIANTS, damage, "sand")
    if name == "sandstone":
        return _pick(SANDSTONE_VARIANTS, damage, "sandstone")
    if name == "red_sandstone":
        return _pick(RED_SANDSTONE_VARIANTS, damage, "red_sandstone")
    if name == "quartz_block":
        return _pick(QUARTZ_VARIANTS, damage, "quartz_block")
    if name == "prismarine":
        return _pick(PRISMARINE_VARIANTS, damage, "prismarine")
    if name == "sponge":
        return _pick(SPONGE_VARIANTS, damage, "sponge")
    if name == "coal":
        return _pick(COAL_VARIANTS, damage, "coal")
    if name == "golden_apple":
        return _pick(GOLDEN_APPLE_VARIANTS, damage, "golden_apple")
    if name == "monster_egg":
        return _pick(MONSTER_EGG_VARIANTS, damage, "infested_stone")
    if name == "cobblestone_wall":
        return "mossy_cobblestone_wall" if damage == 1 else "cobblestone_wall"
    if name in RECORD_MAP:
        return RECORD_MAP[name]
    if name in SIMPLE_RENAMES:
        return SIMPLE_RENAMES[name]
    if name.startswith("gold_"):
        return "golden_" + name.removeprefix("gold_")
    if name.startswith("wood_"):
        return "wooden_" + name.removeprefix("wood_")
    return name


def strip_sec(s: str) -> str:
    return STRIP_SEC_RE.sub("", s)


def _replace_range(lines: list[str], start: str, end: str, replacement: list[str]) -> None:
    a = next((i for i, line in enumerate(lines) if start in line), -1)
    if a < 0:
        return
    b = next((i for i in range(a, len(lines)) if end in lines[i]), -1)
    if b < 0:
        return
    lines[a : b + 1] = replacement


MF = "\ue01a"  # Private-use Magic Find glyph used in SkyBlock lore

LORE_FIXES: list[tuple[re.Pattern[str], str, object]] = [
    (
        re.compile(r"^ULTIMATE_LEGION;[1-5]$"),
        "Magic Find §7by",
        lambda item_id, lines: _replace_range(
            lines,
            "Increases all",
            "players.",
            [
                f"§7Increases all §cCombat §7stats by §e0.{item_id[-1]}%",
                "§7per player within §b30 §7blocks of you,",
                "§7up to §c20 §7players.",
            ],
        ),
    ),
    (
        re.compile(r"^POTION_MAGIC_FIND;[2-4]$"),
        "chance to find rare items",
        lambda item_id, lines: _replace_range(
            lines,
            "chance to find rare items",
            "monsters and bosses",
            [
                f"§7Gain §b+{ {'2': '5', '3': '7.5'}.get(item_id[-1], '10') }{MF} Magic Find§7."
            ],
        ),
    ),
    (
        re.compile(r"^ENTROPY_SUPPRESSOR$"),
        "Wisp Pet",
        lambda _id, lines: lines.__setitem__(
            slice(None),
            [
                line
                for line in lines
                if "Wisp Pet is active" not in line
                and not (line.startswith(" ") and line.endswith("Magic Find"))
            ],
        ),
    ),
    (
        re.compile(r"^MEGALODON;[34]$"),
        "missing health",
        lambda _id, lines: (
            lines.__setitem__(
                slice(None),
                [line for line in lines if not line.startswith("§7Magic Find:")],
            ),
            _replace_range(
                lines,
                "Deal up to",
                "missing health",
                [f"§7Grants §b+0.1-10{MF} Magic Find §7on §9Sharks§7."],
            ),
        ),
    ),
    (
        re.compile(r"^GRANDMA_WOLF;[0-5]$"),
        f"{MF} Magic Find",
        lambda _id, lines: lines.__setitem__(
            slice(None),
            [
                "  §3+?☯ Combat Wisdom" if f"{MF} Magic Find" in line else line
                for line in lines
            ],
        ),
    ),
    (
        re.compile(r"^(CHANCE|LUCK);[1-7]$"),
        "§9",
        lambda _id, lines: (
            (idx := next((i for i, l in enumerate(lines) if l.startswith("§9Chance") or l.startswith("§9Luck")), -1)) >= 0
            and lines.insert(idx + 1, "§cRemoved in 0.27.3: merged into Looting.")
        ),
    ),
]


def apply_lore_fixes(item_id: str, lore: list[str]) -> list[str]:
    for pat, stale, fn in LORE_FIXES:
        if not pat.match(item_id):
            continue
        if not any(stale in line for line in lore):
            return lore
        out = list(lore)
        if pat.pattern.startswith("^POTION_MAGIC_FIND"):
            mf = {"2": "5", "3": "7.5"}.get(item_id[-1], "10")
            _replace_range(
                out,
                "chance to find rare items",
                "monsters and bosses",
                [f"§7Gain §b+{mf}{MF} Magic Find§7."],
            )
        else:
            fn(item_id, out)  # type: ignore[operator]
        return out
    return lore


def clean_sort_name(item_id: str, display_name: str, lore: list[str]) -> str:
    plain = strip_sec(display_name)
    if plain == "Enchanted Book" and ";" in item_id:
        for line in lore:
            cl = strip_sec(line).strip()
            if cl and cl != "Combinable in Anvil":
                return cl
    return plain


def sanitize_field(s: str) -> str:
    return s.replace("\\", "\\\\").replace("\t", " ").replace("\r", "").replace("\n", " ")


def encode_lore(lines: list[str]) -> str:
    return "\\n".join(
        line.replace("\\", "\\\\").replace("\t", " ").replace("\r", "").replace("\n", " ")
        for line in lines
    )


def extract_skull_hash(nbt: str) -> str:
    m = TEX_RE.search(nbt)
    if not m:
        return ""
    raw = m.group(1)
    try:
        dec = base64.b64decode(raw + "===").decode("utf-8", "ignore")
        um = URL_RE.search(dec)
        if um:
            return um.group(1)
    except Exception:
        pass
    return "b64:" + raw


def main() -> int:
    zip_path = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_ZIP
    out_path = Path(sys.argv[2]) if len(sys.argv) > 2 else DEFAULT_OUT
    if not zip_path.exists():
        print(f"error: NEU-REPO zip not found: {zip_path}", file=sys.stderr)
        return 1

    entries: list[tuple[str, str]] = []
    with zipfile.ZipFile(zip_path) as zf:
        for info in zf.infolist():
            name = info.filename
            if info.is_dir() or not name.endswith(".json") or "/items/" not in name:
                continue
            try:
                data = json.loads(zf.read(info))
            except Exception:
                continue
            item_id = data.get("internalname", "")
            if not item_id:
                continue
            if (
                item_id.endswith("_MONSTER")
                or item_id.endswith("_NPC")
                or item_id.endswith("_BOSS")
                or item_id.endswith("_MINIBOSS")
            ):
                continue

            display_name = data.get("displayname") or item_id
            lore = data.get("lore") or []
            if not isinstance(lore, list):
                lore = []
            lore = [str(l) for l in lore]
            lore = apply_lore_fixes(item_id, lore)

            legacy_id = str(data.get("itemid") or "minecraft:stone")
            damage = int(data.get("damage") or 0)
            nbt = str(data.get("nbttag") or "")

            model_match = MODEL_RE.search(nbt)
            if model_match and model_match.group(1) == "minecraft":
                mc_item = model_match.group(2)
            else:
                mc_item = map_legacy_item(legacy_id, damage)

            glint = "ench:[" in nbt
            dye_hex = ""
            if "leather" in legacy_id or mc_item.startswith("leather_"):
                cm = COLOR_RE.search(nbt)
                if cm:
                    rgb = int(cm.group(1)) & 0xFFFFFF
                    dye_hex = f"{rgb:06x}"

            meta_parts: list[str] = []
            if glint:
                meta_parts.append("g")
            if dye_hex:
                meta_parts.append(dye_hex)
            meta = ":".join(meta_parts)

            skull_hash = extract_skull_hash(nbt) if mc_item == "player_head" else ""

            row = "\t".join(
                [
                    sanitize_field(item_id),
                    sanitize_field(display_name),
                    sanitize_field(mc_item),
                    meta,
                    sanitize_field(skull_hash),
                    encode_lore(lore),
                ]
            )
            sort_key = clean_sort_name(item_id, display_name, lore).lower()
            entries.append((sort_key, row))

    entries.sort(key=lambda pair: (pair[0], pair[1]))
    tsv_body = "\n".join(row for _, row in entries)
    if '"###' in tsv_body or "###" in tsv_body:
        print("error: delimiter collision in TSV body", file=sys.stderr)
        return 1

    out_path.parent.mkdir(parents=True, exist_ok=True)
    header = (
        "//! Embedded compact SkyBlock item catalog generated by `scripts/gen_item_catalog.py`.\n"
        "//!\n"
        "//! Data source: NotEnoughUpdates-REPO (MIT License)\n"
        "//! https://github.com/NotEnoughUpdates/NotEnoughUpdates-REPO\n"
        "//!\n"
        "//! Stored as `.rs` so Horizon Launcher native-build staging includes it.\n"
        "//! Columns (tab-separated): `id`, `display_name`, `mc_item`, `meta` (`g`, `rrggbb`, `g:rrggbb`),\n"
        "//! `skull_hash`, `lore` (lines joined by literal `\\n`, backslashes escaped as `\\\\`).\n\n"
        'pub(super) const ITEM_CATALOG_TSV: &str = r###"'
    )
    footer = '"###;\n'
    out_path.write_text(header + tsv_body + footer, encoding="utf-8")
    size_kb = out_path.stat().st_size / 1024.0
    print(f"wrote {len(entries)} items to {out_path} ({size_kb:.0f} KB)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
