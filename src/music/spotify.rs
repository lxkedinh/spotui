use std::io::Result;

use rspotify::{
    AuthCodeSpotify, Config, Credentials, OAuth, clients::OAuthClient, model::AdditionalType,
    scopes,
};

pub struct SpotifyProvider {
    client: AuthCodeSpotify,
    pub is_playing: bool,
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

        let mut provider = Self {
            client: client,
            is_playing: false,
        };

        provider.init_playback_state().await.unwrap();

        provider
    }

    async fn init_playback_state(&mut self) -> Result<()> {
        let playback = self
            .client
            .current_playback(None, None::<&[AdditionalType]>)
            .await
            .expect("Could not get playback state 1")
            .expect("Could not get playback state 2");

        self.is_playing = playback.is_playing;

        Ok(())
    }

    pub async fn toggle_playback(&mut self) -> Result<()> {
        if self.is_playing {
            self.pause().await.unwrap();
        } else {
            self.play().await.unwrap();
        }

        Ok(())
    }

    async fn play(&mut self) -> Result<()> {
        if !self.is_playing {
            self.client
                .resume_playback(None, None)
                .await
                .expect("Could not resume playback");

            self.is_playing = true;
        }

        Ok(())
    }

    async fn pause(&mut self) -> Result<()> {
        if self.is_playing {
            self.client
                .pause_playback(None)
                .await
                .expect("Could not resume playback");

            self.is_playing = false;
        }

        Ok(())
    }

    pub async fn skip(&mut self) -> Result<()> {
        self.client
            .next_track(None)
            .await
            .expect("Could not skip to next track");

        Ok(())
    }

    pub async fn rewind(&mut self) -> Result<()> {
        self.client
            .previous_track(None)
            .await
            .expect("Could not rewind to previous track");

        Ok(())
    }
}
