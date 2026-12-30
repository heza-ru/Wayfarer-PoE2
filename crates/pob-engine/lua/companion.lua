-- Methods for AI assistants, added to the bridge's method table.
-- Replies are short and use names rather than internal ids, because every character costs the assistant context.
local M = ...
local null = __native.null

local MAX_RESULTS = 50

local function getBuild()
	local build = main.modes["BUILD"]
	if not build or not build.calcsTab or not build.calcsTab.mainOutput then
		error("no build is open; use open_build first", 0)
	end
	return build
end

local function clean(text)
	return (tostring(text):gsub("%^x%x%x%x%x%x%x", ""):gsub("%^%d", ""):gsub("{[^}]*}", ""):gsub("\r\n?", "\n"):gsub("%[[^%]|]+|([^%]]+)%]", "%1"):gsub("%[([^%]]+)%]", "%1"))
end

local function sortedKeys(tbl)
	local keys = {}
	for key, value in pairs(tbl or {}) do
		if value then keys[#keys + 1] = tostring(key) end
	end
	table.sort(keys)
	return keys
end

local function lines(tbl)
	local out = {}
	for _, line in ipairs(tbl or {}) do
		if type(line) == "string" then out[#out + 1] = clean(line) end
	end
	return out
end

-- Empty Lua tables would become JSON objects, so leave empty lists out
local function list(tbl)
	return tbl and tbl[1] and tbl or nil
end

-- ---------------------------------------------------------------------------
-- Game data
-- ---------------------------------------------------------------------------

local builders = {}

function builders.gem(add)
	for id, gem in pairs(data.gems) do
		local effect = gem.grantedEffect or {}
		add(id, gem.name, (gem.tagString or "") .. " " .. (effect.description or ""), function()
			return {
				type = effect.support and "support" or gem.gemType,
				tags = gem.tagString,
				description = effect.description and clean(effect.description),
				tier = gem.Tier,
				max_level = gem.naturalMaxLevel,
				attribute_weights = { str = gem.reqStr, dex = gem.reqDex, int = gem.reqInt },
				weapon = gem.weaponRequirements,
				lineage = effect.isLineage or nil,
			}
		end)
	end
end

function builders.base(add)
	for id, base in pairs(data.itemBases) do
		add(id, base.name, base.type .. " " .. (base.subType or "") .. " " .. (base.implicit or ""), function()
			return {
				type = base.type,
				sub_type = base.subType,
				implicit = base.implicit and clean(base.implicit),
				requirements = base.req,
				weapon = base.weapon,
				armour = base.armour,
				flask = base.flask,
				charm = base.charm,
				tags = list(sortedKeys(base.tags)),
			}
		end)
	end
end

function builders.unique(add)
	for category, uniques in pairs(data.uniques) do
		for _, raw in ipairs(uniques) do
			local text = clean(raw)
			local name, base = text:match("^%s*([^\n]+)\n([^\n]+)")
			if name then
				add(category .. ":" .. name .. ":" .. base, name, text, function()
					return { category = category, base = base, text = text }
				end)
			end
		end
	end
end

local modSources = { Item = "gear", Jewel = "jewel", Flask = "flask", Charm = "charm", Corruption = "corruption", Desecrated = "desecrated", Bloodmarked = "bloodmarked", ["Prospero's Coin"] = "coin", IncursionLimb = "limb" }

function builders.modifier(add)
	for source, label in pairs(modSources) do
		for id, mod in pairs(data.itemMods[source] or {}) do
			local text = table.concat(lines(mod), "\n")
			if text ~= "" then
				add(label .. ":" .. id, text, (mod.affix or "") .. " " .. table.concat(mod.modTags or {}, " "), function()
					local spawns = {}
					for index, key in ipairs(mod.weightKey or {}) do
						if (mod.weightVal and mod.weightVal[index] or 0) > 0 then spawns[#spawns + 1] = key end
					end
					return { source = label, affix_type = mod.type, affix = mod.affix ~= "" and mod.affix or nil, item_level = mod.level, group = mod.group, tags = list(mod.modTags), can_appear_on = list(spawns) }
				end)
			end
		end
	end
end

function builders.rune(add)
	for name, slots in pairs(data.itemMods.Runes) do
		local effects, search = {}, {}
		local level, kind
		for slot, mod in pairs(slots) do
			effects[slot] = table.concat(lines(mod), "\n")
			search[#search + 1] = slot .. " " .. effects[slot]
			level, kind = mod.levelReq or level, mod.type or kind
		end
		add(name, name, table.concat(search, " "), function()
			return { type = kind, level = level, effects = effects }
		end)
	end
end

local function skillNames(ids)
	local out = {}
	for _, id in ipairs(ids or {}) do
		out[#out + 1] = data.skills[id] and data.skills[id].name or id
	end
	return out
end

-- PoB's monster table only covers what can be raised as a spectre or tamed as a beast
function builders.monster(add)
	for id, monster in pairs(data.spectres) do
		add(id, monster.name, (monster.monsterCategory or "") .. " " .. table.concat(monster.spawnLocation or {}, " "), function()
			return {
				category = monster.monsterCategory,
				found_in = list(monster.spawnLocation),
				skills = list(skillNames(monster.skillList)),
				life_multiplier = monster.life,
				damage_multiplier = monster.damage,
				resistances = { fire = monster.fireResist, cold = monster.coldResist, lightning = monster.lightningResist, chaos = monster.chaosResist },
				spirit_cost = monster.spectreReservation,
			}
		end)
	end
end

function builders.area(add)
	for id, area in pairs(data.worldAreas) do
		add(id, area.name, table.concat(area.tags or {}, " "), function()
			local monsters = {}
			for _, monsterId in ipairs(area.monsterVarieties or {}) do
				local monster = data.spectres[monsterId]
				if monster and not isValueInArray(monsters, monster.name) then monsters[#monsters + 1] = monster.name end
			end
			return { act = area.act, level = area.level, is_map = area.isMap, tags = list(area.tags), known_monsters = list(monsters) }
		end)
	end
end

function builders.keyword(add)
	for id, keyword in pairs(data.keywordPopups) do
		if keyword.name ~= "" and keyword.description ~= "" then
			add(id, clean(keyword.name), keyword.description, function()
				return { description = clean(keyword.description) }
			end)
		end
	end
end

local function craftMods(mods)
	local out = {}
	for slot, modId in pairs(mods or {}) do
		local mod = type(modId) == "string" and (data.itemMods.Item[modId] or data.itemMods.Exclusive[modId] or data.itemMods.Jewel[modId])
		if mod then out[tostring(slot)] = table.concat(lines(mod), "\n") end
	end
	return next(out) and out or nil
end

function builders.essence(add)
	for id, essence in pairs(data.essences) do
		add(id, essence.name, essence.type or "", function()
			return { type = essence.type, guaranteed_modifier = craftMods(essence.mods) }
		end)
	end
end

function builders.emotion(add)
	for id, emotion in pairs(data.emotions) do
		add(id, emotion.name, "liquid emotion delirium jewel", function()
			local effects = {}
			for jewel, mods in pairs(emotion.mods or {}) do effects[jewel] = craftMods(mods) end
			return { jewel_modifier = next(effects) and effects or nil, for_time_lost_jewels = emotion.radiusJewel or nil, tier_level = emotion.tierLevel }
		end)
	end
end

-- Notables that an amulet can be anointed with
function builders.anoint(add)
	for id, node in pairs(main:LoadTree(latestTreeVersion).nodes) do
		if node.recipe and node.recipe[1] then
			local stats = lines(node.sd)
			add(tostring(id), node.dn, table.concat(stats, " ") .. " " .. table.concat(node.recipe, " "), function()
				return { emotions = list(node.recipe), stats = list(stats) }
			end)
		end
	end
end

local function titleCase(text)
	return (text:gsub("(%a)([%w']*)", function(first, rest) return first:upper() .. rest end))
end

function builders.affinity(add)
	for name, affinity in pairs(data.affinities) do
		add(name, titleCase(name), table.concat(lines(affinity), " ") .. " " .. (affinity.tag or ""), function()
			return { counts_items_with = affinity.tag, bonuses_in_order = list(lines(affinity)) }
		end)
	end
end

function builders.charm_empowerment(add)
	for name, bonuses in pairs(data.charmEmpowerments) do
		add(name, titleCase(name), table.concat(lines(bonuses), " "), function()
			return { bonuses = list(lines(bonuses)) }
		end)
	end
end

function builders.currency(add)
	for id, name in pairs(LoadModule("Data/CurrencyNames")) do
		-- The list still has currency that only exists in the first game
		if not id:find("AtlasExiles", 1, true) then
			add(id, name, id, function() return {} end)
		end
	end
end

local indexes = {}

local function getIndex(kind)
	local builder = builders[kind]
	if not builder then
		error("unknown kind '" .. tostring(kind) .. "'; use one of: " .. table.concat(sortedKeys(builders), ", "), 0)
	end
	if not indexes[kind] then
		local index = { entries = {}, byId = {} }
		builder(function(id, name, text, describe)
			local entry = { id = id, name = name, search = (name .. " " .. clean(text)):lower(), describe = describe }
			index.entries[#index.entries + 1] = entry
			index.byId[id] = entry
		end)
		table.sort(index.entries, function(a, b)
			if a.name ~= b.name then return a.name < b.name end
			return a.id < b.id
		end)
		indexes[kind] = index
	end
	return indexes[kind]
end

local function describe(kind, entry)
	local out = entry.describe()
	out.kind, out.id, out.name = kind, entry.id, entry.name
	return out
end

M.ai_search_data = function(p)
	local query = tostring(p.query or ""):lower()
	local words = {}
	for word in query:gmatch("%S+") do words[#words + 1] = word end
	local limit = math.max(1, math.min(tonumber(p.limit) or 10, MAX_RESULTS))
	local ranked = { {}, {}, {} }
	local total = 0
	for _, entry in ipairs(getIndex(p.kind).entries) do
		local matches = true
		for _, word in ipairs(words) do
			if not entry.search:find(word, 1, true) then matches = false break end
		end
		if matches then
			total = total + 1
			local name = entry.name:lower()
			local rank = name == query and 1 or name:find(query, 1, true) and 2 or 3
			table.insert(ranked[rank], entry)
		end
	end
	table.sort(ranked[2], function(a, b)
		if #a.name ~= #b.name then return #a.name < #b.name end
		return a.id < b.id
	end)
	local results = {}
	for _, entries in ipairs(ranked) do
		for _, entry in ipairs(entries) do
			if #results < limit then results[#results + 1] = describe(p.kind, entry) end
		end
	end
	return { total = total, results = list(results) }
end

M.ai_data_kinds = function()
	local out = {}
	for kind in pairs(builders) do out[kind] = #getIndex(kind).entries end
	return { kinds = out, tree_version = latestTreeVersion }
end

-- ---------------------------------------------------------------------------
-- The open build
-- ---------------------------------------------------------------------------

local function itemLines(modLines)
	local out = {}
	for _, modLine in ipairs(modLines or {}) do
		local text = itemLib.formatModLine(modLine)
		if text then out[#out + 1] = clean(text) end
	end
	return out
end

local function describeItem(item)
	return {
		name = item.name,
		rarity = item.rarity,
		base = item.baseName,
		quality = item.quality and item.quality > 0 and item.quality or nil,
		item_level = item.itemLevel,
		corrupted = item.corrupted or nil,
		runes = list(item.runes),
		rune_mods = list(itemLines(item.runeModLines)),
		enchants = list(itemLines(item.enchantModLines)),
		implicits = list(itemLines(item.implicitModLines)),
		explicits = list(itemLines(item.explicitModLines)),
	}
end

M.ai_items = function()
	local build = getBuild()
	local equipped, empty = {}, {}
	for _, slot in ipairs(build.itemsTab.orderedSlots) do
		local item = build.itemsTab.items[slot.selItemId]
		local available = not slot.inactive
		if slot.nodeId then
			available = build.spec.allocNodes[slot.nodeId] ~= nil
		elseif slot.weaponSet then
			-- Slots of the weapon set not in use are hidden, but their items matter
			available = available and (item ~= nil or slot:IsShown())
		else
			available = available and slot:IsShown()
		end
		if available and item then
			local out = describeItem(item)
			out.slot = slot.slotName
			out.weapon_set = slot.weaponSet
			equipped[#equipped + 1] = out
		elseif available then
			empty[#empty + 1] = slot.slotName
		end
	end
	return { equipped = list(equipped), empty_slots = list(empty) }
end

M.ai_skills = function()
	local build = getBuild()
	local groups = {}
	for index, group in ipairs(build.skillsTab.socketGroupList) do
		local gems = {}
		for gemIndex, gem in ipairs(group.gemList) do
			local effect = gem.gemData and gem.gemData.grantedEffect or gem.grantedEffect
			gems[#gems + 1] = {
				index = gemIndex,
				name = effect and effect.name or gem.nameSpec,
				support = effect and effect.support or nil,
				level = gem.level,
				quality = gem.quality ~= 0 and gem.quality or nil,
				enabled = gem.enabled == false and false or nil,
				problem = gem.errMsg and clean(gem.errMsg) or nil,
			}
		end
		groups[#groups + 1] = {
			group = index,
			label = group.displayLabel and clean(group.displayLabel) or nil,
			main_skill = index == build.mainSocketGroup or nil,
			enabled = group.enabled == false and false or nil,
			from_item_or_passive = group.source and true or nil,
			gems = list(gems),
		}
	end
	return { groups = list(groups) }
end

M.ai_passives = function()
	local build = getBuild()
	local spec = build.spec
	local out = { keystones = {}, notables = {}, ascendancy = {}, jewel_sockets = {} }
	local small = {}
	for nodeId, node in pairs(spec.allocNodes) do
		local entry = { id = nodeId, name = node.dn, stats = list(lines(node.sd)) }
		if node.type == "ClassStart" or node.type == "AscendClassStart" then
			-- Free starting points
		elseif node.ascendancyName then
			out.ascendancy[#out.ascendancy + 1] = entry
		elseif node.type == "Keystone" then
			out.keystones[#out.keystones + 1] = entry
		elseif node.type == "Notable" then
			out.notables[#out.notables + 1] = entry
		elseif node.type == "Socket" then
			local item = build.itemsTab.items[spec.jewels[nodeId]]
			entry.stats = nil
			entry.jewel = item and item.name or "empty"
			out.jewel_sockets[#out.jewel_sockets + 1] = entry
		else
			local text = table.concat(lines(node.sd), ", ")
			small[text] = (small[text] or 0) + 1
		end
	end
	for _, entries in pairs(out) do
		table.sort(entries, function(a, b) return a.name < b.name or a.name == b.name and a.id < b.id end)
	end
	for key in pairs(out) do out[key] = list(out[key]) end
	local used, ascendancyUsed = spec:CountAllocNodes()
	out.class, out.ascendancy_name = spec.curClassName, spec.curAscendClassName
	out.points_used, out.ascendancy_points_used = used, ascendancyUsed
	out.small_passives = next(small) and small or nil
	return out
end

local exportStats = {
	{ "Life", "Life" }, { "EnergyShield", "Energy Shield" }, { "Mana", "Mana" }, { "Spirit", "Spirit" }, { "TotalEHP", "Effective hit pool" },
	{ "CombinedDPS", "Main skill DPS (combined)" }, { "FullDPS", "Full DPS" }, { "AverageDamage", "Average damage" }, { "Speed", "Uses per second" }, { "CritChance", "Critical hit chance %" },
	{ "Armour", "Armour" }, { "Evasion", "Evasion" }, { "BlockChance", "Block chance %" },
	{ "FireResist", "Fire resistance %" }, { "ColdResist", "Cold resistance %" }, { "LightningResist", "Lightning resistance %" }, { "ChaosResist", "Chaos resistance %" },
	{ "Str", "Strength" }, { "Dex", "Dexterity" }, { "Int", "Intelligence" },
}

-- The whole build as text, for chatbots that cannot use tools
M.ai_export = function()
	local build = getBuild()
	local output = build.calcsTab.mainOutput
	local text = {}
	local function add(format, ...) text[#text + 1] = select("#", ...) > 0 and string.format(format, ...) or format end
	local passives, skills, items = M.ai_passives(), M.ai_skills(), M.ai_items()

	add("# Path of Exile 2 build: %s", build.buildName or "Unnamed")
	add("Level %d %s, %s. Passive points used: %d. Numbers are calculated by Path of Building.", build.characterLevel, passives.class, passives.ascendancy_name or "no ascendancy", passives.points_used)
	add("\n## Stats")
	for _, stat in ipairs(exportStats) do
		local value = output[stat[1]]
		if type(value) == "number" and value ~= 0 then add("- %s: %s", stat[2], formatNumSep(tostring(round(value, 1)))) end
	end
	add("\n## Skills")
	for _, group in ipairs(skills.groups or {}) do
		local gems = {}
		for _, gem in ipairs(group.gems or {}) do
			gems[#gems + 1] = string.format("%s (%slevel %s%s)", gem.name or "?", gem.support and "support, " or "", tostring(gem.level), gem.quality and ", quality " .. gem.quality or "")
		end
		add("- %s%s%s", group.main_skill and "MAIN: " or "", table.concat(gems, " + "), group.enabled == false and " [disabled]" or "")
	end
	add("\n## Equipment")
	for _, item in ipairs(items.equipped or {}) do
		add("- %s: %s (%s %s)", item.slot, item.name, item.rarity:lower(), item.base or "")
		for _, key in ipairs({ "enchants", "implicits", "rune_mods", "explicits" }) do
			for _, line in ipairs(item[key] or {}) do add("  - %s", (line:gsub("\n", "; "))) end
		end
	end
	if items.empty_slots then add("- Empty: %s", table.concat(items.empty_slots, ", ")) end
	add("\n## Passives")
	for _, key in ipairs({ "ascendancy", "keystones", "notables" }) do
		for _, node in ipairs(passives[key] or {}) do
			add("- %s (%s): %s", node.name, key == "ascendancy" and key or key:sub(1, -2), (table.concat(node.stats or {}, "; "):gsub("\n", "; ")))
		end
	end
	for _, stat in ipairs(sortedKeys(passives.small_passives)) do
		add("- %dx small: %s", passives.small_passives[stat], (stat:gsub("\n", "; ")))
	end
	return { text = table.concat(text, "\n") }
end

M.ai_suggest_passives = function(p)
	getBuild()
	local known = false
	local names = {}
	for _, stat in ipairs(data.powerStatList) do
		if stat.stat then
			names[#names + 1] = stat.stat
			known = known or stat.stat == p.stat
		end
	end
	if not known then error("cannot score '" .. tostring(p.stat) .. "'; use one of: " .. table.concat(names, ", "), 0) end
	local maxPoints = math.max(1, math.min(tonumber(p.max_points) or 5, 15))
	local limit = math.max(1, math.min(tonumber(p.limit) or 10, MAX_RESULTS))
	local power = M.tree_power({ stat = p.stat, maxDepth = maxPoints })
	local rows, questRewards = {}, {}
	for _, row in ipairs(power.report) do
		local distance = tonumber(row.pathDist)
		if not row.allocated and distance and distance <= maxPoints and row.power > 0 then
			local node = getBuild().spec.nodes[row.id]
			if node and node.isQuestReward then
				questRewards[#questRewards + 1] = { id = row.id, name = row.name, gain = row.power, stats = list(lines(node.sd)) }
			else
				rows[#rows + 1] = { id = row.id, name = row.name, type = row.type, points = distance, gain_alone = row.power, gain_per_point_with_path = row.pathPower, stats = node and list(lines(node.sd)) }
			end
		end
	end
	table.sort(rows, function(a, b)
		if a.gain_per_point_with_path ~= b.gain_per_point_with_path then return a.gain_per_point_with_path > b.gain_per_point_with_path end
		return a.id < b.id
	end)
	for index = #rows, limit + 1, -1 do rows[index] = nil end
	table.sort(questRewards, function(a, b)
		if a.gain ~= b.gain then return a.gain > b.gain end
		return a.id < b.id
	end)
	return { stat = p.stat, suggestions = list(rows), quest_rewards_not_in_build = list(questRewards) }
end

-- Options PoB shows for this build, or every option that matches a query
M.ai_config = function(p)
	local query = p and p.query and tostring(p.query):lower()
	local shown = M.config_visibility().visibility
	local current = M.get_config()
	local out = {}
	for _, option in ipairs(M.list_config_options().options) do
		local label = option.label ~= null and clean(option.label) or option.var
		local tooltip = option.tooltip ~= null and clean(option.tooltip) or ""
		local matches = not query or (label .. " " .. option.var .. " " .. tooltip):lower():find(query, 1, true)
		if matches and (shown[option.var] or query) then
			local choices = nil
			if type(option.list) == "table" and #option.list > 0 then
				choices = {}
				for index, choice in ipairs(option.list) do
					choices[index] = { value = choice.val, label = choice.label ~= null and clean(tostring(choice.label)) or nil }
				end
			end
			local value = current.config[option.var]
			local assumed = nil
			if value == nil then assumed = current.placeholder[option.var] end
			if value == nil and assumed == nil then assumed = option.defaultState end
			if value == nil and (assumed == nil or assumed == null) and choices then assumed = choices[1].value end
			out[#out + 1] = {
				var = option.var,
				label = label,
				type = option.type,
				section = option.section,
				explanation = tooltip ~= "" and tooltip or nil,
				value = value,
				assumed = assumed,
				affects_build = shown[option.var] or false,
				choices = choices,
			}
		end
	end
	return { options = list(out) }
end

M.ai_loadouts = function()
	return {
		passive_trees = M.list_specs().specs,
		item_sets = M.list_item_sets().itemSets,
		skill_sets = M.list_skill_sets().skillSets,
		config_sets = M.get_config().sets,
	}
end

local currencyNames
-- Turns the item ids of the Currency Exchange into names
M.ai_currency_names = function(p)
	if not currencyNames then
		currencyNames = {}
		for _, gem in pairs(data.gems) do
			if gem.gameId then currencyNames[gem.gameId] = currencyNames[gem.gameId] or gem.name end
		end
		for _, kind in ipairs({ "currency", "essence", "emotion", "gem", "base" }) do
			for _, entry in ipairs(getIndex(kind).entries) do
				currencyNames[entry.id] = currencyNames[entry.id] or entry.name
			end
		end
	end
	local out = {}
	for _, id in ipairs(p.ids) do out[id] = currencyNames[id] end
	return { names = out }
end

M.ai_plan_path = function(p)
	local node = getBuild().spec.nodes[tonumber(p.id)]
	if node and node.isQuestReward and not node.alloc then
		return { id = node.id, name = node.dn, points = 0, quest_reward = true, stats = list(lines(node.sd)) }
	end
	return M.path_plan(p)
end
