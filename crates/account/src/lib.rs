//! Signing in at pathofexile.com and reading the user's characters.
//! Uses Path of Building's client, for personal use. The login is kept in Windows Credential Manager.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use base64::prelude::{Engine, BASE64_URL_SAFE_NO_PAD};
use reqwest::blocking::Client;
use reqwest::{StatusCode, Url};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const CLIENT_ID: &str = "pob";
const SCOPES: &str = "account:profile account:leagues account:characters account:trade";
/// The addresses registered for the client
const PORTS: [u16; 3] = [49082, 49083, 49084];
const TOKEN_URL: &str = "https://www.pathofexile.com/oauth/token";
const SIGN_IN_TIME: Duration = Duration::from_secs(180);

#[derive(Clone, Serialize, Deserialize)]
struct Login {
    access: String,
    refresh: String,
    expires: u64,
}

pub struct Account {
    client: Client,
    login: Mutex<Option<Login>>,
    /// The game's servers asked not to be contacted before this moment
    wait_until: Mutex<Option<Instant>>,
}

fn stored() -> Result<keyring::Entry> {
    Ok(keyring::Entry::new("poe2-companion", "pathofexile.com")?)
}

fn stored_login() -> Option<Login> {
    serde_json::from_str(&stored().ok()?.get_password().ok()?).ok()
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn random() -> Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).ok().context("no random numbers available")?;
    Ok(BASE64_URL_SAFE_NO_PAD.encode(bytes))
}

fn form(fields: &[(&str, &str)]) -> Result<String> {
    Ok(Url::parse_with_params("http://localhost/", fields)?.query().unwrap_or_default().to_string())
}

impl Account {
    pub fn new() -> Result<Self> {
        let client = Client::builder().user_agent(concat!("poe2-companion/", env!("CARGO_PKG_VERSION"))).timeout(Duration::from_secs(30)).build()?;
        Ok(Self { client, login: Mutex::new(stored_login()), wait_until: Mutex::default() })
    }

    /// The app and the AI connector share the stored login, and either may have renewed it since.
    fn login(&self) -> Option<Login> {
        let mut login = self.login.lock().unwrap();
        if let Some(newer) = stored_login() {
            *login = Some(newer);
        }
        login.clone()
    }

    pub fn signed_in(&self) -> bool {
        self.login().is_some()
    }

    pub fn sign_out(&self) {
        *self.login.lock().unwrap() = None;
        if let Ok(entry) = stored() {
            let _ = entry.delete_credential();
        }
    }

    /// Opens the browser and waits for the user to allow access.
    pub fn sign_in(&self) -> Result<()> {
        let listener = PORTS.iter().find_map(|port| TcpListener::bind(("127.0.0.1", *port)).ok()).context("could not wait for the sign-in; close Path of Building and try again")?;
        let redirect = format!("http://localhost:{}", listener.local_addr()?.port());
        let (state, verifier) = (random()?, random()?);
        let challenge = BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(&verifier));
        let url = Url::parse_with_params(
            "https://www.pathofexile.com/oauth/authorize",
            [
                ("client_id", CLIENT_ID),
                ("response_type", "code"),
                ("scope", SCOPES),
                ("state", &state),
                ("redirect_uri", &redirect),
                ("code_challenge", &challenge),
                ("code_challenge_method", "S256"),
            ],
        )?;
        open::that_detached(url.as_str())?;
        let code = wait_for_code(&listener, &state)?;
        let body = form(&[
            ("client_id", CLIENT_ID),
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", &redirect),
            ("scope", SCOPES),
            ("code_verifier", &verifier),
        ])?;
        self.request_login(body)?;
        Ok(())
    }

    fn request_login(&self, body: String) -> Result<Login> {
        let reply = self.client.post(TOKEN_URL).header("content-type", "application/x-www-form-urlencoded").body(body).send().context("could not reach pathofexile.com")?;
        let status = reply.status();
        if matches!(status, StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED) {
            self.sign_out();
            bail!("your sign-in has ended; sign in again");
        }
        if !status.is_success() {
            // Keeps the login: the server may only be down for a moment
            bail!("pathofexile.com answered {status}; try again in a moment");
        }
        let reply: Value = serde_json::from_str(&reply.text()?).context("unexpected reply from pathofexile.com")?;
        let field = |key: &str| reply[key].as_str().map(str::to_string).with_context(|| format!("the sign-in reply has no {key}"));
        let login = Login { access: field("access_token")?, refresh: field("refresh_token")?, expires: now() + reply["expires_in"].as_u64().unwrap_or(3600) };
        if let Err(e) = stored().and_then(|entry| Ok(entry.set_password(&serde_json::to_string(&login)?)?)) {
            log::warn!("the login could not be stored: {e}");
        }
        *self.login.lock().unwrap() = Some(login.clone());
        Ok(login)
    }

    fn renew(&self, login: &Login) -> Result<Login> {
        self.request_login(form(&[("client_id", CLIENT_ID), ("grant_type", "refresh_token"), ("refresh_token", &login.refresh)])?)
    }

    fn get(&self, path: &[&str]) -> Result<Value> {
        if let Some(wait) = self.wait_until.lock().unwrap().and_then(|until| until.checked_duration_since(Instant::now())) {
            bail!("the game's servers ask to wait {} more seconds", wait.as_secs() + 1);
        }
        let mut login = self.login().context("not signed in; sign in from the app first")?;
        if login.expires <= now() + 60 {
            login = self.renew(&login)?;
        }
        let mut url = Url::parse("https://api.pathofexile.com/")?;
        url.path_segments_mut().ok().context("bad address")?.pop_if_empty().extend(path);
        for attempt in 0..2 {
            let reply = self.client.get(url.clone()).bearer_auth(&login.access).send().context("could not reach pathofexile.com")?;
            match reply.status() {
                StatusCode::UNAUTHORIZED if attempt == 0 => login = self.renew(&login)?,
                StatusCode::TOO_MANY_REQUESTS => {
                    let seconds = reply.headers().get("retry-after").and_then(|v| v.to_str().ok()?.parse().ok()).unwrap_or(60);
                    *self.wait_until.lock().unwrap() = Some(Instant::now() + Duration::from_secs(seconds));
                    bail!("the game's servers ask to wait {seconds} seconds");
                }
                StatusCode::NOT_FOUND => bail!("that character was not found"),
                status if status.is_success() => return serde_json::from_str(&reply.text()?).context("unexpected reply from pathofexile.com"),
                status => bail!("pathofexile.com answered {status}"),
            }
        }
        bail!("sign in again")
    }

    pub fn characters(&self) -> Result<Value> {
        let mut reply = self.get(&["character", "poe2"])?;
        Ok(json!({ "characters": reply["characters"].take() }))
    }

    /// The character as the game sent it
    pub fn character(&self, name: &str) -> Result<Value> {
        let mut reply = self.get(&["character", "poe2", name])?;
        let character = reply["character"].take();
        if !character.is_object() {
            bail!("the reply has no character data");
        }
        Ok(character)
    }
}

/// Answers the browser when it returns from pathofexile.com. Other requests, such as for an icon, are ignored.
fn wait_for_code(listener: &TcpListener, state: &str) -> Result<String> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + SIGN_IN_TIME;
    while Instant::now() < deadline {
        let Ok((stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        if let Some(outcome) = answer(stream, state) {
            return outcome;
        }
    }
    bail!("the sign-in was not finished in time")
}

fn answer(mut stream: TcpStream, state: &str) -> Option<Result<String>> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).ok()?;
    let outcome = read_redirect(&line, state);
    let message = match &outcome {
        Some(Ok(_)) => "Signed in. You can close this tab and return to the app.",
        Some(Err(_)) => "The sign-in did not finish. Return to the app and try again.",
        None => "",
    };
    let body = format!("<!doctype html><meta charset=utf-8><body style='background:#0a0806;color:#c4b896;font:20px Georgia;text-align:center;padding-top:20vh'>{message}");
    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    outcome
}

fn read_redirect(request: &str, state: &str) -> Option<Result<String>> {
    let path = request.strip_prefix("GET ")?.split(' ').next()?;
    let url = Url::parse("http://localhost").ok()?.join(path).ok()?;
    let value = |key: &str| url.query_pairs().find(|(k, _)| k == key).map(|(_, v)| v.into_owned());
    // Anything without our state did not come from this sign-in
    if value("state")? != state {
        return None;
    }
    match value("code") {
        Some(code) => Some(Ok(code)),
        None => Some(Err(anyhow::anyhow!("access was not allowed"))),
    }
}

#[cfg(test)]
mod tests {
    use super::read_redirect;

    #[test]
    fn only_our_own_sign_in_is_accepted() {
        assert_eq!(read_redirect("GET /?code=abc&state=s1 HTTP/1.1", "s1").unwrap().unwrap(), "abc");
        assert!(read_redirect("GET /?error=access_denied&state=s1 HTTP/1.1", "s1").unwrap().is_err());
        assert!(read_redirect("GET /?code=abc&state=other HTTP/1.1", "s1").is_none());
        assert!(read_redirect("GET /favicon.ico HTTP/1.1", "s1").is_none());
    }
}
