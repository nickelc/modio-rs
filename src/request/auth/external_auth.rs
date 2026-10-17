use std::fmt;

use serde::ser::Serialize;
use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::auth::AccessToken;

/// Request an access token for currently supported providers.
pub struct ExternalAuth<'a, T> {
    http: &'a Client,
    fields: ExternalAuthFields<'a, T>,
}

#[derive(Serialize)]
struct ExternalAuthFields<'a, T> {
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<&'a str>,
    #[serde(rename = "date_expires", skip_serializing_if = "Option::is_none")]
    expired_at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    terms_agreed: Option<bool>,
    #[serde(flatten)]
    others: T,
}

#[derive(Serialize)]
pub struct Discord<'a> {
    #[serde(rename = "discord_token")]
    token: &'a str,
}

impl<'a> Discord<'a> {
    pub const fn new(token: &'a str) -> Self {
        Self { token }
    }
}

#[derive(Serialize)]
pub struct EpicGames<'a> {
    #[serde(rename = "id_token")]
    token: &'a str,
}

impl<'a> EpicGames<'a> {
    pub const fn new(token: &'a str) -> Self {
        Self { token }
    }
}

#[derive(Serialize)]
pub struct Google<'a> {
    #[serde(rename = "id_token")]
    token: &'a str,
}

impl<'a> Google<'a> {
    pub const fn new(token: &'a str) -> Self {
        Self { token }
    }
}

#[derive(Serialize)]
pub struct MetaQuest<'a> {
    device: &'a str,
    nonce: &'a str,
    user_id: u64,
    access_token: &'a str,
}

impl<'a> MetaQuest<'a> {
    pub const fn new(device: &'a str, nonce: &'a str, user_id: u64, access_token: &'a str) -> Self {
        Self {
            device,
            nonce,
            user_id,
            access_token,
        }
    }
}

#[derive(Serialize)]
pub struct OpenID<'a> {
    #[serde(rename = "id_token")]
    token: &'a str,
}

impl<'a> OpenID<'a> {
    pub fn new(token: &'a str) -> Self {
        Self { token }
    }
}

#[derive(Serialize)]
pub struct PSN<'a> {
    auth_code: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    env: Option<u32>,
}

impl<'a> PSN<'a> {
    pub fn new(auth_code: &'a str) -> Self {
        Self {
            auth_code,
            env: None,
        }
    }
}

#[derive(Serialize)]
pub struct Steam<'a> {
    appdata: &'a str,
}

impl<'a> Steam<'a> {
    pub const fn new(appdata: &'a str) -> Self {
        Self { appdata }
    }
}

#[derive(Serialize)]
pub struct Switch<'a> {
    #[serde(rename = "id_token")]
    token: &'a str,
}

impl<'a> Switch<'a> {
    pub const fn new(token: &'a str) -> Self {
        Self { token }
    }
}

#[derive(Serialize)]
pub struct Xbox<'a> {
    #[serde(rename = "xbox_token")]
    token: &'a str,
}

impl<'a> Xbox<'a> {
    pub const fn new(token: &'a str) -> Self {
        Self { token }
    }
}

impl<'a, T> ExternalAuth<'a, T> {
    pub(crate) const fn new(http: &'a Client, others: T) -> Self {
        Self {
            http,
            fields: ExternalAuthFields {
                email: None,
                expired_at: None,
                terms_agreed: None,
                others,
            },
        }
    }

    pub const fn email(mut self, email: &'a str) -> Self {
        self.fields.email = Some(email);
        self
    }

    pub const fn expired_at(mut self, expired_at: u64) -> Self {
        self.fields.expired_at = Some(expired_at);
        self
    }

    pub const fn terms_agreed(mut self, terms_agreed: bool) -> Self {
        self.fields.terms_agreed = Some(terms_agreed);
        self
    }
}

impl<'a> ExternalAuth<'a, PSN<'a>> {
    pub const fn env(mut self, env: u32) -> Self {
        self.fields.others.env = Some(env);
        self
    }
}

pub trait Provider: Route<Params = ()> {}

macro_rules! impl_route {
    ($($Type:ident = $path:literal;)*) => {
        $(
            impl<'a> Route for $Type<'a> {
                type Params = ();

                const METHOD: http::Method = http::Method::POST;
                const TOKEN_REQUIRED: bool = false;

                fn params(&self) -> Self::Params {}

                fn path(_: &Self::Params) -> impl fmt::Display {
                    $path
                }
            }
            impl Provider for $Type<'_> {}
        )*
    };
}

impl_route! {
    Discord   = "/external/discordauth";
    EpicGames = "/external/epicgamesauth";
    Google    = "/external/googleauth";
    MetaQuest = "/external/oculusauth";
    OpenID    = "/external/openidauth";
    PSN       = "/external/psnauth";
    Steam     = "/external/steamauth";
    Switch    = "/external/switchauth";
    Xbox      = "/external/xboxauth";
}

impl<T: Serialize + Provider> IntoFuture for ExternalAuth<'_, T> {
    type Output = Output<AccessToken>;
    type IntoFuture = ResponseFuture<AccessToken>;

    fn into_future(self) -> Self::IntoFuture {
        match RequestBuilder::from_route2::<T>(()).form(&self.fields) {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        Discord<'_>;
        params()
        route(ExternalAuthDiscord)
        path("/external/discordauth")
    }

    #[test]
    fn path2() {
        assert_eq!(Discord::path(&()).to_string(), "/external/discordauth");
        assert_eq!(EpicGames::path(&()).to_string(), "/external/epicgamesauth");
        assert_eq!(Google::path(&()).to_string(), "/external/googleauth");
        assert_eq!(MetaQuest::path(&()).to_string(), "/external/oculusauth");
        assert_eq!(OpenID::path(&()).to_string(), "/external/openidauth");
        assert_eq!(PSN::path(&()).to_string(), "/external/psnauth");
        assert_eq!(Steam::path(&()).to_string(), "/external/steamauth");
        assert_eq!(Switch::path(&()).to_string(), "/external/switchauth");
        assert_eq!(Xbox::path(&()).to_string(), "/external/xboxauth");
    }
}
