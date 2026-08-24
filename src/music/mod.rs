use std::io::Result;

use crate::music::spotify::SpotifyProvider;

pub mod spotify;

pub enum StreamingProvider {
    Spotify(SpotifyProvider),
}

impl StreamingProvider {
    pub async fn toggle_playback(&mut self) -> Result<()> {
        match self {
            StreamingProvider::Spotify(p) => p.toggle_playback().await,
        }
    }

    pub async fn skip(&mut self) -> Result<()> {
        match self {
            StreamingProvider::Spotify(p) => p.skip().await,
        }
    }

    pub async fn rewind(&mut self) -> Result<()> {
        match self {
            StreamingProvider::Spotify(p) => p.rewind().await,
        }
    }
}
