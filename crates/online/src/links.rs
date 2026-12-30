//! Addresses of the raw build code behind share links.
//! Site list from PoB Redux (MIT, Copyright (c) 2026 Judd), limited to Path of Exile 2.

pub const SUPPORTED_SITES: &str = "maxroll.gg, pobb.in, pob.codes, poe.ninja, poe2db.tw, pastebin.com, rentry.co";

/// Only known sites are contacted, and only at an address built here.
pub fn download_url(link: &str) -> Option<String> {
    let rest = link.trim();
    let rest = rest.strip_prefix("https://").or_else(|| rest.strip_prefix("http://")).unwrap_or(rest);
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    let (host, path) = rest.split_once('/')?;
    let path = path.split(['?', '#']).next()?.trim_end_matches('/');
    let id = |prefix: &str| path.strip_prefix(prefix).filter(|id| is_id(id));
    match host {
        "maxroll.gg" => Some(format!("https://maxroll.gg/poe2/api/pob/{}", id("poe2/pob/")?)),
        "pobb.in" => Some(format!("https://pobb.in/pob/{}", id("")?)),
        "pob.codes" => Some(format!("https://api.pob.codes/{}/raw", id("b/")?)),
        "poe.ninja" => Some(format!("https://poe.ninja/poe2/pob/raw/{}", id("poe2/pob/").or_else(|| id("pob/"))?)),
        "poe2.ninja" => Some(format!("https://poe.ninja/poe2/pob/raw/{}", id("pob/")?)),
        "poe2db.tw" => Some(format!("https://poe2db.tw/pob/{}/raw", id("pob/")?)),
        "pastebin.com" => Some(format!("https://pastebin.com/raw/{}", id("")?)),
        "rentry.co" => Some(format!("https://rentry.co/paste/{}/raw", id("")?)),
        _ => None,
    }
}

fn is_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
}

#[cfg(test)]
mod tests {
    use super::download_url;

    #[test]
    fn known_links_map_to_their_code() {
        let expect = |link: &str, url: &str| assert_eq!(download_url(link).as_deref(), Some(url), "{link}");
        expect("https://pobb.in/abc123", "https://pobb.in/pob/abc123");
        expect("https://www.maxroll.gg/poe2/pob/xyz/?a=1", "https://maxroll.gg/poe2/api/pob/xyz");
        expect("poe.ninja/poe2/pob/1f", "https://poe.ninja/poe2/pob/raw/1f");
        expect("https://poe2db.tw/pob/abc#x", "https://poe2db.tw/pob/abc/raw");
    }

    #[test]
    fn other_addresses_are_refused() {
        for link in ["https://example.com/abc", "https://pobb.in/", "https://pobb.in/../etc", "https://pobb.in.evil.com/abc", "https://maxroll.gg/poe/pob/x", "abc"] {
            assert_eq!(download_url(link), None, "{link}");
        }
    }
}
