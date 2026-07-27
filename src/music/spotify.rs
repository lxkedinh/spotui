use std::io::Result;

use rspotify::{AuthCodeSpotify, Config, Credentials, OAuth, clients::OAuthClient, scopes};

pub struct SpotifyProvider {
    client: AuthCodeSpotify,
}

impl SpotifyProvider {
    pub async fn new() -> Self {
        let credentials = Credentials::from_env()
            .expect("Missing RSPOTIFY_CLIENT_ID and RSPOTIFY_CLIENT_SECRET from env");

        let oauth = OAuth::from_env(scopes!(
            "user-read-playback-state",
            "user-modify-playback-state"
        ))
        .expect("Could not process Spotify OAuth scopes successfully");

        let config = Config {
            token_cached: true,
            token_refreshing: true,
            ..Default::default()
        };

        let client = AuthCodeSpotify::with_config(credentials, oauth, config);

        let url = client.get_authorize_url(false).unwrap();

        client
            .prompt_for_token(&url)
            .await
            .expect("Couldn't authenticate successfully");

        Self { client: client }
    }

    pub async fn play(&self) -> Result<()> {
        self.client
            .resume_playback(None, None)
            .await
            .expect("Could not resume playback");

        Ok(())
    }
}
