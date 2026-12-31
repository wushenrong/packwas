// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use eros::context;
use reqwest;

const APP_USER_AGENT: &str = concat!(
    "wushenrong/",
    env!("CARGO_PKG_NAME"),
    "/",
    env!("CARGO_PKG_VERSION")
);

#[context("Unable to create HTTP client")]
fn create_http_request_client() -> eros::Result<reqwest::blocking::Client> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(APP_USER_AGENT)
        .build()?;

    Ok(client)
}

#[context("Unable to fetch XML: {url}")]
pub fn fetch_xml_manifest<R>(url: &str) -> eros::Result<R>
where
    R: for<'de> serde::Deserialize<'de>,
{
    let xml = create_http_request_client()?.get(url).send()?.text()?;

    let manifest = quick_xml::de::from_str(&xml)?;

    Ok(manifest)
}

#[context("Unable to fetch JSON: {url}")]
pub fn fetch_json_manifest<R>(url: &str) -> eros::Result<R>
where
    R: for<'de> serde::Deserialize<'de>,
{
    let manifest = create_http_request_client()?.get(url).send()?.json()?;

    Ok(manifest)
}
