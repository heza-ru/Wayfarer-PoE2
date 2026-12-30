"""End-to-end check: talks to the connector as an MCP client would.

Usage: python check_connector.py <connector.exe> <pob folder> <build.xml>
"""
import hashlib
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time

exe, pob_root, build_file = sys.argv[1:4]


class Client:
    def __init__(self, builds, *flags):
        self.process = subprocess.Popen(
            [exe, "--pob-root", pob_root, "--builds", str(builds), *flags],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding="utf-8")
        self.next_id = 0

    def request(self, method, params=None):
        self.next_id += 1
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params or {}}) + "\n")
        self.process.stdin.flush()
        reply = json.loads(self.process.stdout.readline())
        assert reply["id"] == self.next_id, reply
        return reply

    def call(self, name, /, **arguments):
        start = time.time()
        result = self.request("tools/call", {"name": name, "arguments": arguments})["result"]
        text = result["content"][0]["text"]
        print(f"{'FAIL' if result['isError'] else 'ok':4} {name:20} {(time.time() - start) * 1000:6.0f} ms {len(text):7} chars")
        assert not result["isError"], text
        assert len(text) < 20000, "reply too long for an assistant"
        return json.loads(text) if text.startswith("{") else text

    def fails(self, name, expected, /, **arguments):
        result = self.request("tools/call", {"name": name, "arguments": arguments})["result"]
        text = result["content"][0]["text"]
        assert result["isError"] and expected in text, (name, text)
        assert "traceback" not in text, text
        print(f"ok   {name} refused: {text[:90]}")

    def close(self):
        self.process.stdin.close()
        assert self.process.wait(20) == 0


def names(result):
    return [entry["name"] for entry in result.get("results", [])]


with tempfile.TemporaryDirectory() as folder:
    builds = pathlib.Path(folder)
    shutil.copy(build_file, builds / "Mine.xml")
    before = hashlib.sha256((builds / "Mine.xml").read_bytes()).hexdigest()

    c = Client(builds)
    hello = c.request("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "check", "version": "1"}})["result"]
    assert hello["protocolVersion"] == "2025-06-18"
    c.process.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
    tools = c.request("tools/list")["result"]["tools"]
    print(len(tools), "tools,", len(json.dumps(tools)), "chars of definitions")
    assert "save_build_copy" not in [t["name"] for t in tools]
    assert c.request("nope")["error"]["code"] == -32601

    # Game data works with no build open
    print(c.call("game_data_kinds"))
    assert names(c.call("search_game_data", kind="gem", query="spark"))[0] == "Spark"
    assert "Bonemeld" in names(c.call("search_game_data", kind="unique", query="bonemeld"))
    samples = {"base": "wrapped cap", "modifier": "maximum life", "rune": "soul core helmet", "monster": "lightless", "area": "clearfell", "keyword": "freeze", "essence": "essence of the body", "currency": "exalted", "emotion": "liquid ire", "anoint": "energy shield", "affinity": "aegis", "charm_empowerment": "chaos"}
    for kind, query in samples.items():
        result = c.call("search_game_data", kind=kind, query=query, limit=2)
        assert result["total"] > 0, (kind, query)
        print("     ", json.dumps(result["results"][0], ensure_ascii=False)[:260])

    assert names(c.call("search_game_data", kind="currency", query="exalted"))[0] == "Exalted Orb"
    assert c.call("search_passives", query="Pain Attunement")
    c.fails("get_items", "no build is open")
    assert c.call("new_build", **{"class": "Witch"})["className"] == "Witch"
    print("     ", str(c.call("list_classes"))[:300])
    c.fails("new_build", "Unknown class", **{"class": "Wizard"})
    c.fails("search_game_data", "unknown kind", kind="nope", query="x")
    c.fails("open_build", "no build named", name="../../secret")
    c.fails("open_build", "give one of")
    c.fails("get_stats", "unknown argument", stat="Life")

    assert c.call("list_builds")["builds"][0]["name"] == "Mine"
    c.call("open_build", name="Mine")
    for name in ("build_summary", "check_build", "get_items", "get_skills", "get_passives", "get_config", "list_stat_keys"):
        c.call(name)
    c.call("explain_stat", stat="Life")
    stats = c.call("get_stats", fields=["Life", "TotalEHP", "CombinedDPS"])
    print("     ", stats)
    export = c.call("export_build_text")
    print("\n".join(export.splitlines()[:14]))

    suggestions = c.call("suggest_passives", stat="Life", max_points=4, limit=3)
    print("     ", json.dumps(suggestions, ensure_ascii=False)[:500])
    c.fails("suggest_passives", "cannot score", stat="Nope")

    # Online services
    leagues = c.call("list_leagues")["leagues"]
    print("     ", leagues)
    prices = c.call("currency_prices", query="orb", limit=6)
    print("     ", prices)
    assert next(p for p in c.call("currency_prices", query="exalted orb", limit=100)["prices"] if p["name"] == "Exalted Orb")["price"] == 1
    assert any("'s" in p["name"] or " " in p["name"] for p in c.call("currency_prices", limit=10)["prices"])
    c.fails("currency_prices", "use one of", league="Nope")
    c.call("wiki_page", title=c.call("wiki_search", query="Spark")["pages"][0]["title"])
    c.fails("open_build", "not a build link", link="https://example.com/x")
    c.call("endgame_castles")

    # Upgrades
    config = c.call("get_config")["options"]
    print("     ", len(config), "options affect the build;", config[0])
    c.call("get_config", query="boss")
    print("     ", c.call("set_config", var="enemyIsBoss", value="Pinnacle"))
    c.call("set_config", var="enemyIsBoss", value=None)
    c.call("set_main_skill", index=1)
    for name in ("get_loadouts", "get_notes", "suggest_supports", "suggest_unique_jewels"):
        print("     ", str(c.call(name))[:300])
    assert c.call("plan_path", id=suggestions["suggestions"][0]["id"])["points"] == suggestions["suggestions"][0]["points"]
    assert c.call("plan_path", id=17386)["quest_reward"]
    assert all(s["id"] != 17386 for s in suggestions["suggestions"])
    assert not any("userdata" in o.get("explanation", "") for o in config)
    gear = c.call("suggest_gear", aim="defence")
    print("     ", str(gear)[:700])
    link = c.call("trade_link", item_text=gear["proposals"][0]["raw"], slot=gear["proposals"][0]["slot"], max_price=5, currency="exalted")
    print("     ", str(link)[:400])

    # A change shows in the numbers, and a rollback restores them
    c.call("checkpoint", label="start")
    life = c.call("get_stats", fields=["Life"])["stats"]["Life"]
    if suggestions.get("suggestions"):
        print("     ", c.call("allocate_passive", id=suggestions["suggestions"][0]["id"]))
        changed = c.call("get_stats", fields=["Life"])["stats"]["Life"]
        print("      Life", life, "->", changed)
        assert changed > life
    c.call("rollback", label="start")
    assert c.call("get_stats", fields=["Life"])["stats"]["Life"] == life

    item = "Rarity: RARE\nTest Shell\nWrapped Cap\nItem Level: 60\nImplicits: 0\n+100 to maximum Life"
    preview = c.call("preview_item", text=item, slot="Helmet")
    print("     ", json.dumps(preview, ensure_ascii=False)[:400])
    assert c.call("get_stats", fields=["Life"])["stats"]["Life"] == life
    c.close()
    assert hashlib.sha256((builds / "Mine.xml").read_bytes()).hexdigest() == before
    assert [p.name for p in builds.iterdir()] == ["Mine.xml"]

    c = Client(builds, "--allow-save")
    c.call("open_build", name="Mine")
    c.call("equip_item", text=item, slot="Helmet")
    c.call("save_build_copy", name="Mine (AI)")
    c.fails("save_build_copy", "choose another name", name="Mine (AI)")
    c.call("open_build", name="Mine (AI)")
    assert any(i["name"].startswith("Test Shell") for i in c.call("get_items")["equipped"])
    c.call("compare_build", name="Mine")
    c.close()
    assert hashlib.sha256((builds / "Mine.xml").read_bytes()).hexdigest() == before

print("ALL CHECKS PASSED")
