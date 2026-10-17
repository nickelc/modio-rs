use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Filter, Output, RequestBuilder, Route as Route2};
use crate::response::ResponseFuture;
use crate::types::List;
use crate::types::games::Game;
use crate::util::{Paginate, Paginator};

/// Get all games the authenticated user added or is a team member of.
pub struct GetUserGames<'a> {
    http: &'a Client,
    filter: Option<Filter>,
}

impl<'a> GetUserGames<'a> {
    pub(crate) const fn new(http: &'a Client) -> Self {
        Self { http, filter: None }
    }

    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = Some(filter);
        self
    }
}

impl Route for GetUserGames<'_> {
    type Params = ();

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {}

    fn path(_: &Self::Params) -> impl fmt::Display {
        "/me/games"
    }
}

impl IntoFuture for GetUserGames<'_> {
    type Output = Output<List<Game>>;
    type IntoFuture = ResponseFuture<List<Game>>;

    fn into_future(self) -> Self::IntoFuture {
        let mut builder = RequestBuilder::from_route2::<Self>(());
        if let Some(filter) = self.filter {
            builder = builder.filter(filter);
        }
        match builder.empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

impl<'a> Paginate<'a> for GetUserGames<'a> {
    type Output = Game;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route2::UserGames;

        Paginator::new(self.http, route, self.filter.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetUserGames<'_>;
        params()
        route(UserGames)
        path("/me/games")
    }
}
