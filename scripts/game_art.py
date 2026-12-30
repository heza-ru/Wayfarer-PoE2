"""Copies the interface art and item pictures the app uses out of an installed Path of Exile 2.

Only reads from the game's folder. The pictures belong to Grinding Gear Games and are for personal use.
Run again after a patch:  python game_art.py <game folder> <wallpapers zip>
Needs: pip install pillow pyooz
"""
import collections
import io
import json
import os
import re
import struct
import sys
import zipfile
from pathlib import Path

import ooz
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
UI = ROOT / "app/src/assets/ui"
ART = ROOT / "dist/art/game"
SPEC = ROOT.parent / "PathOfBuilding-PoE2/src/Export/spec.lua"
MASK = (1 << 64) - 1
CHUNK = 262144
IMAGES = "Art/Textures/Interface/2D/2DArt/UIImages/"


def unbundle(data, first=0, last=None):
    head = struct.unpack_from("<I", data, 8)[0]
    total = struct.unpack_from("<Q", data, 20)[0]
    count = struct.unpack_from("<I", data, 36)[0]
    sizes = struct.unpack_from(f"<{count}I", data, 60)
    last = count - 1 if last is None else last
    pos, out = 12 + head, []
    for i, size in enumerate(sizes):
        if first <= i <= last:
            out.append(ooz.decompress(data[pos : pos + size], CHUNK if i < count - 1 else total - CHUNK * (count - 1)))
        pos += size
    return b"".join(out)


def path_hash(path):
    """MurmurHash64A of the lower-case path"""
    b, m = path.lower().encode(), 0xC6A4A7935BD1E995
    h, whole = 0x1337B33F ^ (len(b) * m & MASK), len(b) // 8 * 8
    for (k,) in struct.iter_unpack("<Q", b[:whole]):
        k = k * m & MASK
        k = (k ^ k >> 47) * m & MASK
        h = (h ^ k) * m & MASK
    if b[whole:]:
        h = (h ^ int.from_bytes(b[whole:], "little")) * m & MASK
    h = (h ^ h >> 47) * m & MASK
    return h ^ h >> 47


class Game:
    def __init__(self, folder):
        self.root = Path(folder) / "Bundles2"
        d = unbundle((self.root / "_.index.bin").read_bytes())
        count, p = struct.unpack_from("<I", d)[0], 4
        self.bundles = []
        for _ in range(count):
            size = struct.unpack_from("<I", d, p)[0]
            self.bundles.append(d[p + 4 : p + 4 + size].decode())
            p += 8 + size
        count = struct.unpack_from("<I", d, p)[0]
        self.files = {h: rest for h, *rest in struct.iter_unpack("<QIII", d[p + 4 : p + 4 + 20 * count])}

    def read_many(self, paths):
        """Yields each file that exists, opening every bundle once."""
        by_bundle = collections.defaultdict(list)
        for path in paths:
            if found := self.files.get(path_hash(path)):
                by_bundle[found[0]].append((path, found[1], found[2]))
        for bundle, files in by_bundle.items():
            data = (self.root / f"{self.bundles[bundle]}.bundle.bin").read_bytes()
            for path, offset, size in files:
                first = offset // CHUNK
                yield path, unbundle(data, first, (offset + size - 1) // CHUNK)[offset - first * CHUNK :][:size]

    def pictures(self, paths):
        for path, raw in self.read_many(paths):
            yield path, Image.open(io.BytesIO(raw)).convert("RGBA")


SIZES = dict(Bool=1, Int=4, UInt=4, Float=4, UInt16=2, Enum=4, String=8, Key=16, ShortKey=8, Interval=8)


class Table:
    """One of the game's data tables, with the columns Path of Building describes in spec.lua"""

    def __init__(self, game, name):
        self.d = next(game.read_many([f"data/balance/{name}.datc64"]))[1]
        self.count = struct.unpack_from("<I", self.d)[0]
        self.values = self.d.index(b"\xbb" * 8)
        self.row = (self.values - 4) // self.count
        self.columns, offset = {}, 0
        spec = SPEC.read_text(encoding="utf8")
        start = spec.lower().index(f"\n\t{name}={{")
        for column in re.findall(r"\[\d+\]=\{(.*?)\n\t\t\}", spec[start : spec.index("\n\t},", start)], re.S):
            title, kind, many = (re.search(key + r'="?([^",\n]*)', column)[1] for key in ("name", "type", "list"))
            if title:
                self.columns[title] = offset, kind, many == "true"
            offset += 16 if many == "true" else SIZES[kind]

    def value(self, p, kind):
        if kind == "String":
            start = end = self.values + struct.unpack_from("<Q", self.d, p)[0]
            while self.d[end : end + 2] != b"\0\0":
                end += 2
            return self.d[start:end].decode("utf-16le")
        if kind in ("Key", "ShortKey"):
            key = struct.unpack_from("<Q", self.d, p)[0]
            return None if key == 0xFEFEFEFEFEFEFEFE else key
        return struct.unpack_from("<i", self.d, p)[0]

    def get(self, row, column):
        offset, kind, many = self.columns[column]
        p = 4 + row * self.row + offset
        if not many:
            return self.value(p, kind)
        count, start = struct.unpack_from("<QQ", self.d, p)
        return [self.value(self.values + start + i * SIZES[kind], kind) for i in range(count)]


def join(parts, down=False):
    w, h = zip(*(p.size for p in parts))
    out = Image.new("RGBA", (max(w), sum(h)) if down else (sum(w), max(h)))
    at = 0
    for part in parts:
        out.paste(part, (0, at) if down else (at, 0))
        at += part.height if down else part.width
    return out


def closed(image):
    """Without its empty rows and columns: the pieces of a button have empty edges, which would leave gaps"""
    alpha = image.getchannel("A")
    w, h = image.size
    columns = [x for x in range(w) if alpha.crop((x, 0, x + 1, h)).getextrema()[1] > 8]
    image = join([image.crop((x, 0, x + 1, h)) for x in columns])
    top, bottom = image.getchannel("A").point(lambda a: 255 * (a > 8)).getbbox()[1::2]
    return image.crop((0, top, image.width, bottom))


def interface(game):
    """The window frames and controls. Names on the left are the app's."""
    common, inv, skill = "Common/4K/", "InGame/InventoryPanel/4K/", "InGame/SkillPanel/4K/"
    make, cut = "InGame/CharacterCreation/4K/", "InGame/GemCuttingNew/4K/"
    three = lambda name: [common + name + side for side in ("Left", "Middle", "Right")]
    parts = {
        "titlebar": [common + "PanelTitleBar"],
        "bar": three("WindowTitleBar"),
        "stone": [common + "Background1"],
        "arches": [common + "PanelBottom"],
        "category": [common + "CategoryLine"],
        "search": [common + "SearchLine"],
        "frame": [skill + "SkillPanelFrame"],
        "frame-thin": [inv + "InventoryAreaFrame"],
        "tab": [inv + "TabInventoryInactive"],
        "tab-hover": [inv + "TabInventoryInactiveHover"],
        "tab-on": [inv + "TabInventoryActive"],
        "check": [common + "CheckboxSquareUnchecked"],
        "check-on": [common + "CheckboxSquareChecked"],
        "down": [common + "ButtonTriangleDownNormal"],
        "slider": [common + "SliderButton"],
        "scroll-track": [common + "ScrollbarTrack"],
        "gear": [common + "LoadingScreenGear"],
        "row": [skill + "SkillPanelCollapseGem"],
        "row-item": [skill + "SkillPanelCollapseItem"],
        "row-open": [skill + "SkillPanelExpandGem"],
        "row-item-open": [skill + "SkillPanelExpandItem"],
        "socket-skill": [skill + "SkillPanelSocketActiveExpandGold"],
        "socket-red": [skill + "SkillPanelSocketSupportRedTop"],
        "socket-green": [skill + "SkillPanelSocketSupportGreenTop"],
        "socket-blue": [skill + "SkillPanelSocketSupportBlueTop"],
        "socket-white": [skill + "SkillPanelSocketSupportWhiteTop"],
        "from-item": [skill + "SkillPanelItemIcon"],
        "from-passive": [skill + "SkillPanelAscendancyIcon"],
        "list": [cut + "CategoryButtonRegular"],
        "list-hover": [cut + "CategoryButtonHover"],
        "list-on": [cut + "CategoryButtonPressed"],
    }
    for name, art in (("button", "Generic"), ("main", "Orange")):
        for state, end in (("Normal", ""), ("Hover", "-hover"), ("Pressed", "-down")):
            parts[name + end] = three(f"Button{art}{state}")
    # Every one has 10 blank pixels on its right and bottom, which would show as lines where it repeats
    trim = lambda image: image.crop((0, 0, image.width - 10, image.height - 10))
    pictures = {path: trim(image) for path, image in game.pictures({f"{IMAGES}{p}.dds" for ps in parts.values() for p in ps})}
    save_ui = lambda name, image: image.save(UI / f"{name}.webp", quality=88, alpha_quality=95, method=6)
    for name, paths in parts.items():
        found = [pictures.get(f"{IMAGES}{p}.dds") for p in paths]
        if None in found:
            print("missing:", name, paths)
        else:
            image = join(found)
            if name.startswith("tab"):
                # Down to the stone's foot, and the same room on both sides, so the three states line up
                image = image.crop((9, 0, 277, 56 if name == "tab-on" else 45))
            save_ui(name, closed(image) if name.startswith(("button", "main", "list", "category")) else image)
    thumb = [f"{IMAGES}{common}ScrollbarThumb{part}.dds" for part in ("Top", "Middle", "Bottom")]
    found = {path: trim(image) for path, image in game.pictures(thumb)}
    save_ui("scroll-thumb", join([found[p] for p in thumb], down=True))


def people(game):
    """Class buttons, and a portrait for each class and ascendancy"""
    classes = {
        "Witch": "IntFour", "Sorceress": "IntFourB", "Ranger": "DexFour", "Huntress": "DexFourB", "Warrior": "StrFourB", "Marauder": "StrFour",
        "Mercenary": "StrDexFourB", "Duelist": "StrDexFour", "Monk": "DexIntFourB", "Shadow": "DexIntFour", "Druid": "StrIntFourB", "Templar": "StrIntFour",
    }  # fmt: skip
    wanted = {}
    for name, icon in classes.items():
        wanted[f"{IMAGES}Common/4K/Icon{icon}.dds"] = f"faces/{name}"
        for i in ("1", "2", "3", "3b"):
            wanted[f"{IMAGES}Common/4K/Icon{icon}_{name}{i}.dds"] = f"faces/{name}{i}"
        for state in ("Normal", "Selected"):
            wanted[f"{IMAGES}InGame/CharacterCreation/ClassButtons/4K/ClassButton{name}{state}.dds"] = f"classes/{name}{'-on' if state == 'Selected' else ''}"
    done = 0
    for path, image in game.pictures(wanted):
        save(image, wanted[path])
        done += 1
    print(done, "class pictures")


def save(image, name, limit=None):
    if limit:
        image.thumbnail((limit, limit * 2))
    target = ART / f"{name}.webp"
    target.parent.mkdir(parents=True, exist_ok=True)
    image.save(target, quality=84, method=4)


def stacked(image):
    """Flasks come as glass, back and liquid side by side"""
    w = image.width // 3
    glass, back, liquid = (image.crop((i * w, 0, (i + 1) * w, image.height)) for i in range(3))
    return Image.alpha_composite(Image.alpha_composite(back, liquid), glass)


def items(game):
    """A picture for every item and skill by name; pictures.json says which file has it"""
    base, look, stash, words = (Table(game, t) for t in ("baseitemtypes", "itemvisualidentity", "uniquestashlayout", "words"))
    gems, effects, granted, skills = (Table(game, t) for t in ("skillgems", "gemeffects", "grantedeffects", "activeskills"))
    names = {"items": {}, "skills": {}, "banners": {}}
    picture = lambda row: look.get(row, "DDSFile") if row is not None else ""
    skip = re.compile(r"Microtransactions|/Heist/|QuestItems|HideoutDoodads|/Gems?/|Labyrinth|Hellscape")
    for i in range(base.count):
        name = base.get(i, "Name")
        if name and "[" not in name and not skip.search(base.get(i, "Id")):
            names["items"].setdefault(name, picture(base.get(i, "ItemVisualIdentityKey")))
    for i in range(stash.count):
        names["items"][words.get(stash.get(i, "WordsKey"), "Text2")] = picture(stash.get(i, "ItemVisualIdentity"))
    for i in range(skills.count):
        if (name := skills.get(i, "DisplayName")) and skills.get(i, "Icon"):
            names["skills"].setdefault(name, skills.get(i, "Icon"))
    for i in range(gems.count):
        item, given = gems.get(i, "BaseItemType"), gems.get(i, "GemEffects")
        name = base.get(item, "Name")
        if not name or not given or "[" in name:
            continue
        effect = effects.get(given[0], "GrantedEffect")
        skill = granted.get(effect, "ActiveSkill") if effect is not None else None
        icon = skills.get(skill, "Icon") if skill is not None else ""
        names["skills"][name] = icon or picture(base.get(item, "ItemVisualIdentityKey"))
        if banner := gems.get(i, "HoverImage"):
            names["banners"][name] = f"{banner.replace('Art/2DArt/', 'Art/Textures/Interface/2D/2DArt/')}.dds"

    result = {}
    for kind, table in names.items():
        # Different folders reuse some file names
        targets = {}
        for path in sorted({p for p in table.values() if p}):
            stem = Path(path).stem
            taken = {t.lower() for t in targets.values()}
            targets[path] = stem if stem.lower() not in taken else f"{stem}-{len(targets)}"
        written = set()
        for path, image in game.pictures(targets):
            if "/Flasks/" in path and image.width > image.height * 1.2:
                image = stacked(image)
            save(image, f"{kind}/{targets[path]}", {"items": 160, "skills": 88, "banners": 560}[kind])
            written.add(path)
        result[kind] = {name: targets[path] for name, path in sorted(table.items()) if path in written}
        print(kind, len(result[kind]), "names,", len(written), "pictures,", len(set(targets) - written), "not found")
    (ART / "pictures.json").write_text(json.dumps(result, ensure_ascii=False, separators=(",", ":")), encoding="utf8")


def scenes(wallpapers):
    """Backdrops from the loading screens, without the strip that has the logo"""
    pick = {
        "camp": "ACT1_LoadingScreen", "forest": "ACT3_ForestExpedition", "ship": "ACT4_KalguuranShip_Dead-Ships", "ruins": "ACT5_CrumblingCity",
        "beast": "ACT5_GatesAndTheBeast", "town": "ACT3_Town", "plaza": "ACT5_Plaza", "desert": "ACT2_DesharCityofDeads",
    }  # fmt: skip
    with zipfile.ZipFile(wallpapers) as z:
        for name, scene in pick.items():
            image = Image.open(z.open(f"3840x2160/3840x2160_{scene}.png")).convert("RGB")
            image.crop((0, 0, 3840, 1740)).resize((1920, 870), Image.LANCZOS).save(UI / f"scene-{name}.webp", quality=78, method=6)


if __name__ == "__main__":
    UI.mkdir(parents=True, exist_ok=True)
    installed = Game(sys.argv[1])
    interface(installed)
    people(installed)
    items(installed)
    scenes(sys.argv[2])