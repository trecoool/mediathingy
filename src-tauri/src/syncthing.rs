//! Requests to the Syncthing on this device. The API key is only ever put in the request header.
use crate::common::Res;
use crate::settings;
use mediathingy_core::Error;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use ureq::http::{Response, Uri};
use ureq::tls::TlsConfig;
use ureq::{Agent, Body, RequestBuilder};

/// Reading the index is long, and pausing waits until the downloads have stopped.
const PATIENT: Duration = Duration::from_secs(120);
const QUICK: Duration = Duration::from_secs(4);

pub struct Client(Agent);

impl Default for Client {
    fn default() -> Self {
        // Deprecated for its lack of post-quantum algorithms: no use here, nothing leaves the device.
        #[allow(deprecated)]
        let provider = rustls::crypto::ring::default_provider();
        let tls = TlsConfig::builder()
            .unversioned_rustls_crypto_provider(Arc::new(provider))
            .disable_verification(true)
            .build();
        let config = Agent::config_builder().tls_config(tls).max_redirects(0).max_redirects_will_error(false);
        Client(config.http_status_as_error(false).build().new_agent())
    }
}

pub struct Failure {
    /// No answer at all, as opposed to a refusal.
    pub silent: bool,
    pub text: String,
}

impl From<Failure> for String {
    fn from(failure: Failure) -> String {
        failure.text
    }
}

fn refused(text: String) -> Failure {
    Failure { silent: false, text }
}

fn no_answer(e: ureq::Error) -> Failure {
    Failure { silent: true, text: format!("Syncthing does not answer ({e})") }
}

pub struct Link {
    agent: Agent,
    base: String,
    key: String,
    patience: Duration,
}

/// Certificates are not verified, so only this device may be contacted.
fn local_base(address: &str) -> Res<String> {
    let uri: Uri = address.trim().trim_end_matches('/').parse().map_err(|_| "This address is not valid")?;
    let scheme = uri.scheme_str().filter(|s| ["http", "https"].contains(s));
    let scheme = scheme.ok_or("The address has to start with http:// or https://")?;
    match uri.host() {
        Some("127.0.0.1" | "localhost" | "[::1]") => {}
        _ => return Err("Only the Syncthing of this device can be used: 127.0.0.1".into()),
    }
    Ok(format!("{scheme}://{}", uri.authority().ok_or("This address is not valid")?))
}

impl Link {
    pub fn new(app: &AppHandle, address: &str, key: &str) -> Res<Link> {
        if key.is_empty() {
            return Err("Not connected to Syncthing yet".into());
        }
        // Anything else would not fit in a header.
        if !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err("This is not an API key".into());
        }
        let agent = app.state::<Client>().0.clone();
        Ok(Link { agent, base: local_base(address)?, key: key.into(), patience: PATIENT })
    }

    /// The connection of the settings.
    pub fn saved(app: &AppHandle) -> Res<Link> {
        let settings = settings::get(app);
        Link::new(app, &settings.address, &settings.key)
    }

    /// For what the page waits for.
    pub fn quick(self) -> Link {
        Link { patience: QUICK, ..self }
    }

    pub fn check(&self) -> Result<(), Failure> {
        self.get::<IgnoredAny>("/rest/system/ping", &[]).map(drop)
    }

    pub fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T, Failure> {
        let data = self.bytes(path, query)?;
        serde_json::from_slice(&data).map_err(|e| refused(format!("Unexpected answer of Syncthing to {path}: {e}")))
    }

    pub fn bytes(&self, path: &str, query: &[(&str, &str)]) -> Result<Vec<u8>, Failure> {
        let request = self.prepare(self.agent.get(format!("{}{path}", self.base)), query);
        answer(request.call().map_err(no_answer)?)
    }

    pub fn post(&self, path: &str, query: &[(&str, &str)], body: &Value) -> Result<(), Failure> {
        let request = self.prepare(self.agent.post(format!("{}{path}", self.base)), query);
        answer(request.send_json(body).map_err(no_answer)?).map(drop)
    }

    fn prepare<B>(&self, request: RequestBuilder<B>, query: &[(&str, &str)]) -> RequestBuilder<B> {
        let request = request.header("X-API-Key", &self.key);
        let request = request.config().timeout_global(Some(self.patience)).build();
        query.iter().fold(request, |request, (name, value)| request.query(*name, *value))
    }
}

fn answer(mut response: Response<Body>) -> Result<Vec<u8>, Failure> {
    let status = response.status();
    let body = response.body_mut().with_config().limit(512 << 20).read_to_vec().map_err(no_answer)?;
    match status.as_u16() {
        200..=299 => Ok(body),
        300..=399 => Err(refused("Syncthing wants an address starting with https://".into())),
        401 | 403 => Err(refused("Syncthing refuses this API key".into())),
        _ => Err(refused(format!("Syncthing: {} ({status})", String::from_utf8_lossy(&body).trim()))),
    }
}

/// Part of the index of the media folder; "" is its root. One level when `deep` is false.
pub fn index(app: &AppHandle, prefix: &str, deep: bool) -> Result<Vec<u8>, Error> {
    let folder = settings::get(app).folder;
    if folder.is_empty() {
        return Err(Error::Source("Choose the media folder in the settings first".into()));
    }
    let mut query = vec![("folder", folder.as_str()), ("prefix", prefix)];
    if !deep {
        query.push(("levels", "0"));
    }
    let link = Link::saved(app).map_err(Error::Source)?;
    link.bytes("/rest/db/browse", &query).map_err(|failure| Error::refused(failure.text))
}
