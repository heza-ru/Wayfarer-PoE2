//! Public Path of Exile 2 services. Nothing here needs the user's login.

mod links;

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use reqwest::blocking::{Client, Response};
use reqwest::Url;
use serde_json::{json, Value};

pub use links::{download_url, SUPPORTED_SITES};

const USER_AGENT: &str = concat!("wayfarer-poe2/", env!("CARGO_PKG_VERSION"), " (non-commercial)");
const EXALTED: &str = "Metadata/Items/Currency/CurrencyAddModToRare";
const HOUR: u64 = 3600;
/// Far above any real reply, so a wrong address cannot fill the memory
const MAX_REPLY: usize = 32 * 1024 * 1024;

pub struct Online {
    client: Client,
    cache: Mutex<HashMap<String, (Instant, String)>>,
    /// Item names from the wiki by item id; None when it does not know the item
    wiki_names: Mutex<HashMap<String, Option<String>>>,
}

impl Online {
    pub fn new() -> Result<Self> {
        // Fails when another part of the program has already chosen a provider, which is fine
        #[allow(deprecated)] // ring matches the provider the engine uses
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = Client::builder().user_agent(USER_AGENT).timeout(Duration::from_secs(20)).build()?;
        Ok(Self { client, cache: Mutex::default(), wiki_names: Mutex::default() })
    }

    fn text(&self, url: &str, keep: Duration) -> Result<String> {
        let cached = self.cache.lock().unwrap().get(url).filter(|(at, _)| at.elapsed() < keep).map(|(_, body)| body.clone());
        if let Some(body) = cached {
            return Ok(body);
        }
        let body = self.fetch(url)?.text()?;
        if body.len() > MAX_REPLY {
            bail!("{url} sent too much data");
        }
        self.cache.lock().unwrap().insert(url.to_string(), (Instant::now(), body.clone()));
        Ok(body)
    }

    fn fetch(&self, url: &str) -> Result<Response> {
        let host = Url::parse(url)?.host_str().unwrap_or_default().to_string();
        let reply = self.client.get(url).send().with_context(|| format!("could not reach {host}"))?;
        let status = reply.status();
        if status.as_u16() == 429 {
            let wait = reply.headers().get("retry-after").and_then(|v| v.to_str().ok()).unwrap_or("60");
            bail!("{host} asks to wait {wait} seconds before trying again");
        }
        if !status.is_success() {
            bail!("{host} answered {status}");
        }
        Ok(reply)
    }

    /// The newest version of NeverSink's loot filter
    pub fn neversink_release(&self) -> Result<Value> {
        let reply = self.json("https://api.github.com/repos/NeverSinkDev/NeverSink-Filter-for-PoE2/releases/latest", Duration::from_secs(HOUR))?;
        let version = reply["tag_name"].as_str().filter(|tag| tag.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))).context("GitHub did not name a version")?;
        Ok(json!({ "version": version, "published": reply["published_at"] }))
    }

    /// The newest Wayfarer release on GitHub, or none when the releases page is still empty
    pub fn wayfarer_release(&self) -> Result<Option<Value>> {
        let url = "https://api.github.com/repos/heza-ru/wayfarer-poe2/releases/latest";
        let body = match self.text(url, Duration::from_secs(HOUR)) {
            Ok(body) => body,
            Err(e) if format!("{e:#}").contains("404") => return Ok(None),
            Err(e) => return Err(e),
        };
        let reply: Value = serde_json::from_str(&body).context("unexpected reply from GitHub")?;
        let version = reply["tag_name"].as_str().map(|tag| tag.trim_start_matches('v').to_string()).filter(|tag| !tag.is_empty()).context("GitHub did not name a version")?;
        let page = reply["html_url"].as_str().unwrap_or("https://github.com/heza-ru/wayfarer-poe2/releases").to_string();
        Ok(Some(json!({ "version": version, "url": page, "published": reply["published_at"] })))
    }

    /// A file from a version of NeverSink's loot filter
    pub fn neversink_file(&self, version: &str, path: &str) -> Result<Vec<u8>> {
        let url = Url::parse(&format!("https://raw.githubusercontent.com/NeverSinkDev/NeverSink-Filter-for-PoE2/{version}/{path}"))?;
        Ok(self.fetch(url.as_str())?.bytes()?.to_vec())
    }

    fn json(&self, url: &str, keep: Duration) -> Result<Value> {
        serde_json::from_str(&self.text(url, keep)?).with_context(|| format!("unexpected reply from {url}"))
    }

    /// League names, the current challenge league first
    pub fn leagues(&self) -> Result<Vec<String>> {
        let reply = self.json("https://www.pathofexile.com/api/trade2/data/leagues", Duration::from_secs(HOUR))?;
        let names = reply["result"].as_array().context("no leagues in the reply")?;
        Ok(names.iter().filter(|l| l["realm"] == "poe2").filter_map(|l| l["id"].as_str().map(str::to_string)).collect())
    }

    /// The league asked for, or the current one
    fn league(&self, wanted: Option<&str>) -> Result<String> {
        let leagues = self.leagues()?;
        match wanted {
            None => leagues.into_iter().next().context("no leagues are running"),
            Some(name) => match leagues.iter().find(|l| l.eq_ignore_ascii_case(name)) {
                Some(league) => Ok(league.clone()),
                None => bail!("no league '{name}'; use one of: {}", leagues.join(", ")),
            },
        }
    }

    /// Prices in Exalted Orbs from the newest finished hour of the in-game Currency Exchange.
    /// The reply uses item ids; `name_prices` adds the names.
    pub fn prices(&self, league: Option<&str>) -> Result<Value> {
        let league = self.league(league)?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() / HOUR * HOUR;
        // The last hour can take a while to appear
        for hours in 1..=4 {
            let hour = now - hours * HOUR;
            let url = format!("https://web.poecdn.com/api/currency-exchange/poe2/{hour}");
            let reply = self.json(&url, Duration::from_secs(if hours == 1 { 300 } else { HOUR }))?;
            let prices = hour_prices(&reply, &league);
            if !prices.is_empty() {
                return Ok(json!({ "league": league, "hour_unix": hour, "unit": "Exalted Orb", "prices": prices }));
            }
        }
        bail!("the Currency Exchange has no recent trades in {league}")
    }

    /// Adds a name and picture to each price. `known` has the names Path of Building knows, by item id.
    pub fn name_prices(&self, result: &mut Value, known: &Value) {
        let Some(prices) = result["prices"].as_array_mut() else { return };
        let missing: Vec<String> = prices.iter().filter_map(|p| p["id"].as_str()).filter(|id| known[*id].is_null()).map(str::to_string).collect();
        if let Err(e) = self.ask_wiki_names(&missing) {
            log::warn!("some item names are missing: {e:#}");
        }
        let found = self.wiki_names.lock().unwrap();
        let icons = self.currency_icons().unwrap_or_default();
        for price in prices {
            let id = price["id"].as_str().unwrap_or_default().to_string();
            // Without a name, the last part of the id is still recognisable
            let name = known[&id].as_str().or_else(|| found.get(&id)?.as_deref()).map_or_else(|| name_from_id(&id), str::to_string);
            price["icon"] = json!(icons.get(&name));
            price["name"] = json!(name);
        }
    }

    fn ask_wiki_names(&self, ids: &[String]) -> Result<()> {
        let safe = |id: &str| id.bytes().all(|b| b.is_ascii_alphanumeric() || b"/_-".contains(&b));
        let wanted: Vec<&String> = {
            let known = self.wiki_names.lock().unwrap();
            ids.iter().filter(|id| safe(id) && !known.contains_key(*id)).collect()
        };
        for ids in wanted.chunks(60) {
            let list = ids.iter().map(|id| format!("\"{id}\"")).collect::<Vec<_>>().join(",");
            let url = Url::parse_with_params(
                "https://www.poe2wiki.net/w/api.php",
                [
                    ("action", "cargoquery"),
                    ("format", "json"),
                    ("tables", "items"),
                    ("fields", "items.name,items.metadata_id"),
                    ("limit", "500"),
                    ("where", &format!("items.metadata_id IN ({list})")),
                ],
            )?;
            let reply = self.json(url.as_str(), Duration::ZERO)?;
            let rows = reply["cargoquery"].as_array().context("unexpected reply from the wiki")?;
            let mut known = self.wiki_names.lock().unwrap();
            for id in ids {
                known.insert(id.to_string(), None);
            }
            for row in rows {
                if let (Some(id), Some(name)) = (row["title"]["metadata id"].as_str(), row["title"]["name"].as_str()) {
                    known.insert(id.to_string(), Some(plain_text(name)));
                }
            }
        }
        Ok(())
    }

    /// Official currency pictures by name
    fn currency_icons(&self) -> Result<HashMap<String, String>> {
        let reply = self.json("https://www.pathofexile.com/api/trade2/data/static", Duration::from_secs(24 * HOUR))?;
        let entries = reply["result"].as_array().into_iter().flatten().flat_map(|group| group["entries"].as_array().into_iter().flatten());
        Ok(entries.filter_map(|e| Some((e["text"].as_str()?.to_string(), format!("https://web.poecdn.com{}", e["image"].as_str()?)))).collect())
    }

    /// Who holds the endgame castles
    pub fn castles(&self, league: Option<&str>) -> Result<Value> {
        let league = self.league(league)?;
        let mut url = Url::parse("https://web.poecdn.com/api/endgame-castles/")?;
        url.path_segments_mut().ok().context("bad address")?.pop_if_empty().push(&league);
        let mut reply = self.json(url.as_str(), Duration::from_secs(300)).with_context(|| format!("no castle data for {league}"))?;
        let castles: Vec<Value> = reply["data"]
            .as_array_mut()
            .into_iter()
            .flatten()
            .map(|castle| {
                let state: Vec<&String> = castle["flags"].as_object().into_iter().flatten().map(|(flag, _)| flag).collect();
                json!({
                    "castle": castle["index"], "faction": castle["faction"], "owner": castle["account"],
                    "strength": castle["relative_strength"], "commanders": castle["commanders"], "state": state,
                })
            })
            .collect();
        Ok(json!({ "league": league, "castles": castles, "updated": reply["meta"].take() }))
    }

    pub fn wiki_search(&self, query: &str) -> Result<Value> {
        let url = Url::parse_with_params(
            "https://www.poe2wiki.net/w/api.php",
            [("action", "query"), ("list", "search"), ("format", "json"), ("srlimit", "8"), ("srsearch", query)],
        )?;
        let reply = self.json(url.as_str(), Duration::from_secs(HOUR))?;
        let pages: Vec<Value> = reply["query"]["search"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|page| json!({ "title": page["title"], "summary": plain_text(page["snippet"].as_str().unwrap_or_default()) }))
            .collect();
        Ok(json!({ "pages": pages }))
    }

    pub fn wiki_page(&self, title: &str) -> Result<Value> {
        let url = Url::parse_with_params(
            "https://www.poe2wiki.net/w/api.php",
            [("action", "parse"), ("prop", "wikitext"), ("format", "json"), ("redirects", "1"), ("page", title)],
        )?;
        let reply = self.json(url.as_str(), Duration::from_secs(HOUR))?;
        let Some(text) = reply["parse"]["wikitext"]["*"].as_str() else {
            bail!("the wiki has no page '{title}'; use wiki_search to find the title");
        };
        const LIMIT: usize = 12_000;
        let short: String = text.chars().take(LIMIT).collect();
        Ok(json!({ "title": reply["parse"]["title"], "wikitext": short, "cut_off": short.len() < text.len(), "license": "CC BY-NC-SA 3.0, poe2wiki.net" }))
    }

    /// The Path of Building code behind a share link
    pub fn build_code(&self, link: &str) -> Result<String> {
        let url = download_url(link).with_context(|| format!("not a build link this app can open. Supported: {SUPPORTED_SITES}"))?;
        let code = self.text(&url, Duration::from_secs(60))?.trim().to_string();
        let valid = !code.is_empty() && code.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_+/=".contains(&b));
        if !valid {
            bail!("that link does not contain a Path of Building code");
        }
        Ok(code)
    }
}

/// Average price of each currency by volume, directly in Exalted Orbs or through the currency it trades against most.
fn hour_prices(reply: &Value, league: &str) -> Vec<Value> {
    // item -> [(other item, volume of item, volume of other)]
    let mut trades: HashMap<&str, Vec<(&str, f64, f64)>> = HashMap::new();
    for market in reply["markets"].as_array().into_iter().flatten().filter(|m| m["league"] == league) {
        let (Some(a), Some(b)) = (market["market_pair"][0].as_str(), market["market_pair"][1].as_str()) else { continue };
        let volume = |id: &str| market["volume_traded"][id].as_f64().unwrap_or(0.0);
        let (a_volume, b_volume) = (volume(a), volume(b));
        if a_volume > 0.0 && b_volume > 0.0 {
            trades.entry(a).or_default().push((b, a_volume, b_volume));
            trades.entry(b).or_default().push((a, b_volume, a_volume));
        }
    }
    let direct = |id: &str| -> Option<f64> {
        if id == EXALTED {
            return Some(1.0);
        }
        trades.get(id)?.iter().find(|(other, ..)| *other == EXALTED).map(|(_, own, exalted)| exalted / own)
    };
    let mut prices: Vec<(&str, f64, f64)> = trades
        .iter()
        .filter_map(|(id, markets)| {
            let volume = markets.iter().map(|(_, own, _)| own).sum();
            let through_others = || {
                markets
                    .iter()
                    .filter_map(|(other, own, amount)| direct(other).map(|price| (amount * price, amount * price / own)))
                    .max_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, price)| price)
            };
            Some((*id, direct(id).or_else(through_others)?, volume))
        })
        .collect();
    prices.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    prices.into_iter().map(|(id, price, volume)| json!({ "id": id, "price": price, "traded": volume })).collect()
}

/// Uncut gems have one id per level, which the wiki does not list. Other ids stay recognisable by their last part.
fn name_from_id(id: &str) -> String {
    let last = id.rsplit('/').next().unwrap_or(id);
    let uncut = [("SkillGemUncut", "Skill"), ("SupportGemUncut", "Support"), ("ReservationGemUncut", "Spirit")];
    let gem = uncut.iter().find_map(|(prefix, kind)| Some((kind, last.strip_prefix(prefix)?.parse::<u8>().ok()?)));
    match gem {
        Some((kind, level)) => format!("Uncut {kind} Gem (Level {level})"),
        None => last.to_string(),
    }
}

fn plain_text(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    text.replace("&quot;", "\"").replace("&#039;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn market(league: &str, a: (&str, u64), b: (&str, u64)) -> Value {
        json!({ "league": league, "market_pair": [a.0, b.0], "volume_traded": { a.0: a.1, b.0: b.1 } })
    }

    #[test]
    fn prices_come_from_direct_trades_first() {
        let reply = json!({ "markets": [
            market("Now", ("divine", 10), (EXALTED, 2000)),
            market("Now", ("mirror", 1), ("divine", 500)),
            market("Now", ("chaos", 100), (EXALTED, 50)),
            market("Now", ("chaos", 1000), ("divine", 1)),
            market("Old", ("divine", 1), (EXALTED, 1)),
        ]});
        let prices = hour_prices(&reply, "Now");
        let price = |id: &str| prices.iter().find(|p| p["id"] == id).unwrap()["price"].as_f64().unwrap();
        assert_eq!(price("divine"), 200.0);
        assert_eq!(price("chaos"), 0.5);
        assert_eq!(price("mirror"), 100_000.0);
        assert!(hour_prices(&reply, "Other").is_empty());
    }

    #[test]
    fn uncut_gems_are_named_by_level() {
        assert_eq!(name_from_id("Metadata/Items/Gems/ReservationGemUncut20"), "Uncut Spirit Gem (Level 20)");
        assert_eq!(name_from_id("Metadata/Items/Pinnacle/BurningMonolithKey1"), "BurningMonolithKey1");
    }

    #[test]
    fn wiki_summaries_lose_their_markup() {
        assert_eq!(plain_text("<span class=\"x\">Spark</span> &amp; friends"), "Spark & friends");
    }
}
