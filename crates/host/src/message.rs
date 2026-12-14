use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use stream::Stats;

/// What an app asks of the host.
#[derive(Debug, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum Request {
    /// Streams a file of a torrent or a usenet release; answered with `stream-ready` once
    /// a player can open it, or `stream-files` when the release's file is the page's to
    /// choose.
    StreamOpen {
        id: String,
        torrent: Option<TorrentSource>,
        usenet: Option<UsenetSource>,
        /// Bytes a second.
        bitrate: Option<u64>,
    },
    /// The file of a `stream-files` list to play, by its selector.
    StreamChoose { id: String, selector: String },
    /// Closes every stream without an `id`, as a page that loaded again sends.
    StreamClose { id: Option<String> },
    /// Sends `stream-stats` for the stream twice a second while on.
    StreamStats { id: String, on: bool },
    /// Answered with `torrent-scraped` carrying the same `request`.
    TorrentScrape {
        request: String,
        torrents: Vec<TorrentSource>,
    },
    /// Taken up the next time each engine starts.
    EngineSettings(Settings),
    /// Answered with `engine-cache`; `clear` empties it first while no stream is open.
    EngineCache {
        #[serde(default)]
        clear: bool,
    },
    /// Answered with `engine-networks`: the network adapters a VPN's traffic may be bound to.
    EngineNetworks,
    /// Answered with `engine-probed` carrying the same `request`, once the address serves its
    /// first byte or fails, following redirects.
    EngineProbe {
        request: String,
        url: String,
        #[serde(default)]
        headers: BTreeMap<String, String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TorrentSource {
    pub info_hash: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_idx: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// As Stremio lists them: `tracker:<url>` and `dht:<info hash>`.
    #[serde(default)]
    pub sources: Vec<String>,
}

/// A usenet release as Stremio streams one: its NZB and the servers to fetch it from.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsenetSource {
    pub nzb_url: String,
    /// `nntps://user:password@host:port/connections`, or `nntp://` without TLS.
    pub servers: Vec<String>,
    /// The file to play; without it, the release's only playable file, else the page
    /// chooses one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// Sent when fetching the NZB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
}

/// A torrent or usenet release the app holds itself, such as for a download.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Held {
    pub torrent: Option<TorrentSource>,
    pub usenet: Option<UsenetSource>,
    /// Where to ask which file to serve when the release holds several and names none: the
    /// files are posted as `{"Files": [{"Name", "Size"}]}`, and the answer's `Index` picks
    /// one. Without it, the largest.
    pub choose: Option<String>,
    /// The managed peer a persisted download is allowed to use.
    pub managed_device: Option<String>,
}

/// A file the page may choose, by its selector.
#[derive(Debug, Clone, Serialize)]
pub struct FileChoice {
    pub selector: String,
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// Bytes a second sent to peers; `None` has no cap.
    pub upload: Option<u64>,
    /// Bytes of what was played kept on disk, shared by the kinds of stream the page plays.
    pub cache: u64,
    /// Takes connections from peers and asks the router to forward the port.
    pub incoming: bool,
    pub torrent: bool,
    pub usenet: bool,
    /// Where the engines' traffic leaves; straight out without one.
    pub vpn: Option<Vpn>,
    /// The app's version.
    pub client_version: Option<String>,
    /// The currently provisioned account/device route, if any.
    pub managed_device: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum Vpn {
    /// A WireGuard `.conf`, whose tunnel the host runs itself.
    Wireguard { config: String },
    /// Only out of this network adapter, such as a VPN app's.
    Network { name: String },
}

#[derive(Debug, Serialize)]
pub struct Network {
    pub name: String,
    pub addresses: Vec<String>,
}

/// What the host tells the app.
#[derive(Debug, Serialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum Message {
    /// The file is known and its first bytes can be read at `url`.
    StreamReady {
        id: String,
        url: String,
    },
    /// The release's playable files, for the page to answer with `stream-choose`.
    StreamFiles {
        id: String,
        files: Vec<FileChoice>,
    },
    /// Why the stream looks unable to start: `noPeers`, `noMetadata` or `unavailable`. It
    /// keeps trying.
    StreamProblem {
        id: String,
        problem: &'static str,
    },
    StreamFailed {
        id: String,
        reason: String,
    },
    /// Bytes already read were wrong, so the player should load the stream again.
    StreamCorrupt {
        id: String,
    },
    StreamStats {
        id: String,
        stats: Stats,
    },
    TorrentScraped {
        request: String,
        torrents: BTreeMap<String, Scrape>,
    },
    /// Bytes the disk cache holds and may hold.
    EngineCache {
        used: u64,
        limit: u64,
    },
    EngineNetworks {
        networks: Vec<Network>,
    },
    /// `status` and the file's whole `size` once the first byte came, else `error`.
    EngineProbed {
        request: String,
        status: Option<u16>,
        size: Option<u64>,
        error: Option<String>,
    },
}

/// What trackers report for a torrent, and how it last went here.
#[derive(Debug, Serialize)]
pub struct Scrape {
    pub seeders: Option<u32>,
    pub leechers: Option<u32>,
    /// `played`, `struggled`, `noPeers`, `noMetadata`, `unavailable` or `badData`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<&'static str>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speaks_the_page_shapes() {
        let open = r#"{"type":"stream-open","id":"1","torrent":{"infoHash":"ab","fileIdx":2,"sources":["tracker:udp://t"]},"bitrate":null}"#;
        let Ok(Request::StreamOpen {
            id,
            torrent: Some(torrent),
            ..
        }) = serde_json::from_str(open)
        else {
            panic!("not a torrent stream-open");
        };
        assert_eq!((id.as_str(), torrent.file_idx), ("1", Some(2)));
        let ready = Message::StreamReady {
            id: "1".into(),
            url: "http://x".into(),
        };
        assert_eq!(
            serde_json::to_string(&ready).unwrap(),
            r#"{"type":"stream-ready","id":"1","url":"http://x"}"#
        );
    }
}
