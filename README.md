# aiostreams-engine

The engine that streams torrents and usenet releases for [AIOStreams](https://github.com/Viren070/AIOStreams). It turns what a player asks for into bytes it can read in order, starting as soon as the source allows and holding only what playback needs. The AIOStreams server runs it beside itself, and the desktop and Android apps run it inside them for their own player. It also runs on its own from the command line, for trying a source by hand.

- [Install](#install)
- [Command line](#command-line)
- [Settings](#settings)
- [Beside the AIOStreams server](#beside-the-aiostreams-server)
- [Inside the AIOStreams apps](#inside-the-aiostreams-apps)
- [How torrents stream](#how-torrents-stream)
- [How usenet releases stream](#how-usenet-releases-stream)
- [The repository](#the-repository)
- [Testing](#testing)
- [Licence](#licence)

## Install

### Prebuilt

Every [release](https://github.com/AIOStreams/engine/releases) has the program built for these systems, with a `SHA256SUMS` file to check them against:

| System | File |
| --- | --- |
| Linux, x86_64 | `aiostreams-engine-linux-amd64.tar.gz` |
| Linux, arm64 | `aiostreams-engine-linux-arm64.tar.gz` |
| Windows, x86_64 | `aiostreams-engine-windows-amd64.zip` |
| Windows, arm64 | `aiostreams-engine-windows-arm64.zip` |
| macOS, Apple silicon | `aiostreams-engine-macos-arm64.tar.gz` |
| macOS, Intel | `aiostreams-engine-macos-amd64.tar.gz` |

Each archive holds the one program. The Linux builds need glibc 2.35 or later, as on Ubuntu 22.04 and Debian 12. On Linux, for example:

```sh
curl -fsSLO https://github.com/AIOStreams/engine/releases/latest/download/aiostreams-engine-linux-amd64.tar.gz
tar -xzf aiostreams-engine-linux-amd64.tar.gz
sudo install aiostreams-engine /usr/local/bin/
```

The macOS builds aren't signed, so a copy downloaded in a browser needs `xattr -d com.apple.quarantine aiostreams-engine` before it runs.

### With AIOStreams

The AIOStreams Docker image includes the program. To run AIOStreams from source, put `aiostreams-engine` on the PATH or point `ENGINE_PATH` at it, using the release named by `ENGINE_VERSION` in AIOStreams' `Dockerfile`. Its [deployment guide](https://aiostreams.org/getting-started/deployment#helper-programs) covers the rest.

### From source

With [Rust](https://rustup.rs) installed:

```sh
cargo install --locked --git https://github.com/AIOStreams/engine engine
```

Or, from a clone, `cargo build --release -p engine` builds `target/release/aiostreams-engine`.

## Command line

`aiostreams-engine --help` lists the commands, and `aiostreams-engine <command> --help`, such as `aiostreams-engine torrent fetch --help`, gives a command's options, their defaults and the settings it reads. `--version` prints the version.

```sh
aiostreams-engine serve [--listen ADDR]

aiostreams-engine torrent fetch <torrent> [--file N | --name NAME] [--source S]... [--mib N] [--rate MIB] [--status] [--stats] [--again SECS]
aiostreams-engine torrent stream <torrent> [--file N | --name NAME] [--source S]... [--listen ADDR]
aiostreams-engine torrent download <torrent> [--file N]... [--to DIR] [--source S]...
aiostreams-engine torrent scrape <torrent>... [--source S]...

aiostreams-engine usenet fetch <file.nzb> --provider NEWS... [--file N] [--window N] [--mib N] [--out PATH] [--no-sha1] [--zeros]
aiostreams-engine usenet import <file.nzb> --provider NEWS... [--password P] [--layout]
aiostreams-engine usenet stream <file.nzb> --provider NEWS... [--password P] [--name PART] [--window N] [--listen ADDR]
```

`serve` runs the engines for the AIOStreams server ([below](#beside-the-aiostreams-server)). The rest are for trying a source by hand, where a torrent is an info hash, a magnet or a `.torrent` file:

- `torrent fetch` reads a file from its start as a player would and prints when each step lands. `--rate` paces it like a player at that bitrate, and `--again` reads it again that many seconds after closing the stream.
- `torrent stream` and `usenet stream` serve the file over HTTP for a player.
- `torrent download` writes the files, carrying on from what it has when run again.
- `torrent scrape` asks trackers for seeders and leechers without joining the swarms.
- `usenet fetch` reads a file of a release, with `--zeros` writing lost articles as zeros rather than stopping.
- `usenet import` prints what a release holds, and with `--layout`, where each file's bytes are.

`--source` adds trackers (`tracker:<url>`) and peers (`peer:<address>`). A usenet command's providers come from the environment, so credentials stay off the command line: `--provider NEWS` reads `NEWS_HOST`, `NEWS_PORT`, `NEWS_TLS`, `NEWS_USER`, `NEWS_PASS`, `NEWS_CONNS`, `NEWS_BACKUP`, `NEWS_SKIP_VERIFY` and `NEWS_PIPELINE`. Give `--provider` more than once for several, in order.

A mistake in how a command is given, such as an unknown option, exits with 2 and points at the command's help; a command that fails while running exits with 1.

## Settings

| Variable | What it does |
| --- | --- |
| `ENGINE_LOG` | `error`, `warn` (the default), `info`, `debug` or `trace`, to stderr as `[ms since start] LEVEL crate: message`. |
| `ENGINE_STATE` | A folder where each engine keeps what it learns between runs, in a folder of its own. |
| `ENGINE_TORRENT_DISK` | Bytes of verified pieces kept on disk (`20G`, say), in `cache` under the state folder or `ENGINE_TORRENT_CACHE`. |
| `ENGINE_TORRENT_MEMORY` | Bytes of piece data held in memory across torrents. |
| `ENGINE_TORRENT_UPLOAD` | Bytes a second sent to peers: `0` sends nothing, `unlimited` has no cap. |
| `ENGINE_TORRENT_LISTEN` | A port peers can connect to; with `ENGINE_TORRENT_MAP_PORT=1`, the router is asked to forward it. |
| `ENGINE_TORRENT_BLOCKLIST` | A file or URL of address ranges never dialled or accepted (P2P, DAT or CIDR, gzipped or not). |
| `ENGINE_TORRENT_ENCRYPT=first` | Opens every connection encrypted, not only retries of peers that close on plaintext. |
| `ENGINE_TORRENT_UTP=only` | Opens every connection over uTP. |
| `ENGINE_TORRENT_SEED_RATIO`, `ENGINE_TORRENT_SEED_TIME` | How long downloaded torrents seed: until they have sent that many times what they received, or for that many seconds. |
| `ENGINE_TORRENT_SEED_CACHED=1` | Torrents with pieces in the disk cache go on seeding without a stream. |
| `ENGINE_TORRENT_DOWNLOADS` | Where kept torrents are written. |
| `ENGINE_USENET_MEMORY` | Bytes for articles in flight and in memory (256 MiB by default). |
| `ENGINE_USENET_DISK` | Bytes of articles kept on disk, in `cache` under the state folder or `ENGINE_USENET_CACHE`. |

Under `serve`, the rest of each engine's settings come in the configuration pushed to it ([below](#beside-the-aiostreams-server)); the folders and routes still come from here.

### Routing traffic

`ENGINE_BIND=<interface or address>` keeps traffic on one network, such as a VPN's, and holds it while that network is gone. `ENGINE_PROXY=socks5://[user:password@]host:port` sends it through a SOCKS5 proxy, with name lookups and datagrams too when the proxy relays UDP. `ENGINE_WIREGUARD=<file.conf>` sends it through a WireGuard tunnel the program runs itself, from the `.conf` a VPN provider gives out, with its own TCP/IP stack and name lookups going to the file's `DNS`. While the tunnel is down, connections wait rather than leave around it.

`ENGINE_TORRENT_BIND`, `_PROXY` and `_WIREGUARD`, and the same with `ENGINE_USENET_`, give one engine a route of its own, so torrents can go through a VPN while usenet goes straight out. Engines given the same WireGuard file share one tunnel, as a key can only be connected once.

## Beside the AIOStreams server

The AIOStreams server starts `aiostreams-engine serve` and drives it over HTTP on loopback. The parent writes a token as the first line of its stdin, reads `listening <address>` from its stdout, and sends `Authorization: Bearer <token>` with every request. When its stdin closes, the engine stops. Each engine starts with the first configuration pushed to it, and stops when its configuration is deleted.

Started by Node with an IPC channel, the engine also takes sockets handed over on it: `{"type": "stream", "id", "path", "method", "headers"}` with the socket. It answers on that socket directly, so a player's bytes never pass through the parent, sends `{"type": "progress", "id", ...}` every second and `{"type": "closed", "id", ...}` at the end, and stops on `{"type": "stop", "id"}`. Changes to a release's standing arrive on the same channel as `{"type": "usenet", "release", "damage"}`.

| Request | Answer |
| --- | --- |
| `GET /info` | `version` and `uptimeMs`, with `memory` (resident bytes) and `cpuMs` (CPU time used) where the platform reports them |
| `PUT /log?level=` | Logs from now on at `error`, `warn`, `info`, `debug` or `trace` |
| `GET /route/torrent`, `GET /route/usenet` | How that engine's traffic leaves: the bound network, the proxy's last success and failure, or the WireGuard tunnel's handshake, traffic and last error. `null` while the engine isn't running |
| `PUT /torrent/config`, `DELETE /torrent/config` | Starts the torrent engine with these settings (below), or again when they changed, answering `started`; or stops it |
| `POST /torrent/torrents?wait=<ms>` with `{"source", "sources"}`, or a `.torrent` as `application/x-bittorrent` | The torrent, once its metadata is in or `wait` has passed: `hash`, `name`, `length`, `private`, `files` and `swarm` |
| `GET /torrent/torrents`, `GET /torrent/torrents/<hash>` | Every torrent added, or one |
| `GET`/`HEAD /torrent/torrents/<hash>/files/<index>` | The file, with ranges. Requests for a file share one stream, closed a minute after the last read |
| `GET /torrent/torrents/<hash>/files/<index>/stats` | The open stream's stats |
| `GET`/`HEAD /torrent/torrents/<hash>/archive[?name=&time=]` | Every file as one uncompressed tar, with ranges, under a folder called `name` (the torrent's own name by default) and dated `time` (epoch seconds) |
| `GET /torrent/torrents/<hash>/metainfo` | The `.torrent` |
| `POST /torrent/torrents/<hash>/keep` with `{"files"}` or nothing | Downloads those files, or all, into `ENGINE_TORRENT_DOWNLOADS` |
| `DELETE /torrent/torrents/<hash>[?files=1]` | Removes it, with `files=1` deleting what it wrote |
| `POST /torrent/scrape` with `{"torrents": [{"source", "sources"}], "within"}` | `seeders`, `leechers` and `last` by hash |
| `GET /torrent/status` | Torrents, active ones, streams, connections and rates; bytes downloaded, uploaded and wasted since the engine started; and the disk cache's `bytes`, `budget`, `torrents` and bytes read back (`reads`) |
| `GET /torrent/disk` | Bytes in the disk cache, in kept downloads and in metadata |
| `PUT /usenet/config`, `DELETE /usenet/config` | Providers and settings (below), or stops the usenet engine. A change to providers, memory, disk, the census or fetching restarts it; the rest apply to new streams |
| `POST /usenet/providers/test`, `POST /usenet/providers/speedtest` | Checks a provider as given, without touching the running engine |
| `GET /usenet/stats` | Memory, cache hits, and each provider's state, connections, rate and counters |
| `GET /usenet/disk` | Bytes in the article cache, in kept NZBs and in rebuilt articles |
| `POST /usenet/identify[?keep=1]` with the NZB | Its hash, name, file count, metadata and post date, without importing it; `keep=1` keeps the NZB too |
| `POST /usenet/releases[?password=]` with the NZB | Imports it, or answers with the release already imported: its files (with selectors for the playable ones), `importMs` and `damage` |
| `GET /usenet/releases/<hash>`, `DELETE /usenet/releases/<hash>` | The release, with the census's progress and verdict; or forgets it |
| `GET /usenet/releases/<hash>/nzb` | The NZB it was imported from |
| `GET`/`HEAD /usenet/releases/<hash>/files/<selector>` | The file, with ranges. A selector is a posted file's index or a path inside an archive |
| `GET`/`HEAD /usenet/releases/<hash>/archive[?name=&time=]` | Every file it serves as one uncompressed tar, as for a torrent; the folder is the hash unless `name` is given |
| `POST /usenet/releases/<hash>/check[?samples=N]` | Runs the census again, in full or as a spot check |
| `POST /usenet/releases/<hash>/repair` | Queues a rebuild of the release's lost articles from its PAR2 set; its progress and result show under `damage.repair` |
| `POST /usenet/releases/<hash>/files/<selector>/warm` | Fetches the file's first article ahead of a player |
| `POST /files` with `{"files": [{"paths", "length", "pad"}], "file", "pieceLength", "hashes", "complete"}` | Opens a file another client is downloading, answering `id` and `length`. `files` is the torrent's file list, each with the paths it may be at, `pad` for padding; `hashes` are its pieces' SHA-1s in hex. A piece is served once it is written and matches its hash, waiting up to two minutes for it; `complete` serves the file as it is |
| `GET`/`HEAD /files/<id>`, `DELETE /files/<id>` | The file, with ranges, closed a minute after the last read; or closes it |

The usenet configuration is `{"providers": [{"id", "host", "port", "tls", "tlsSkipVerify", "user", "pass", "connections", "priority", "backup", "pipeline"}]}`, with optional `memory`, `disk`, `prefetchSegments` (the read-ahead window), `streamIdleTimeout`, `matroskaHoleFill`, `discs` (`titles` or `posted`), `repair`, `verifyMode` (`census`, `sample` or `none`), `verifySamples`, `verifyBudgetMs`, `censusShadowConcurrency`, `censusMaxLifetime`, `maxDownloads`, `streamingPriority`, `articleTimeout`, `stallTimeout`, `dialTimeout`, `idleTimeout`, `breakerThreshold` and `breakerCooldown`.

The torrent configuration is `{}` with optional `disk` and `memory` (bytes), `uploadRate` (bytes a second, no cap when left out), `seedRatio`, `seedTime` (seconds), `seedCached`, `listen` (a port), `mapPort`, `blocklist` (a file or URL) and `clientVersion` (AIOStreams' version, which trackers and peers are told), as the variables above describe. Errors come back as `{"error": "..."}`.

## Inside the AIOStreams apps

The desktop and Android apps play streams in their own player, with both engines run by the `host` crate inside the app: two calls, with JSON messages each way, made from Rust on desktop and through JNI on Android. An engine starts with its first stream and stops once none has been open for a while. Its memory, peers and upload cap follow the device profile (`Phone`, `Tv`, `Lite`, `Desktop` or `Server`).

```rust
use host::{Host, Profile};

let host = Host::start(state_dir, Profile::Phone, |message| post_to_page(message.to_json()))?;
host.send_json(r#"{"type":"stream-open","id":"1","torrent":{"infoHash":"..."}}"#);
```

| The app sends | The host answers |
| --- | --- |
| `stream-open`: `id`, a `torrent` (`infoHash`, `fileIdx`, `filename`, `sources`) or a `usenet` release (`nzbUrl`, `servers` as `nntps://user:password@host:port/connections`, `filename`, `userAgent`), and an optional `bitrate` | `stream-ready` with a loopback `url` for the player, or `stream-files` when the release holds several playable files and names none |
| `stream-choose`: `id` and the chosen file's `selector` | `stream-ready` |
| `stream-close`: `id`, or none for every stream | |
| `stream-stats`: `id` and `on` | `stream-stats` twice a second while on |
| `torrent-scrape`: `request` and `torrents` | `torrent-scraped` with `seeders`, `leechers` and `last` by hash |
| `engine-settings`: `upload`, `cache`, `incoming`, `torrent`, `usenet`, `vpn`, `managedDevice` and `clientVersion` (the app's version, which trackers and peers are told) | Nothing; route changes stop active streams and retire the previous engines before using the next route; other settings take effect when the engine restarts |
| `engine-cache`, with `clear` to empty it while no stream is open | `engine-cache` with `used` and `limit` |
| `engine-networks` | `engine-networks`: the network adapters a VPN's traffic can be kept on |
| `engine-probe`: `request`, `url` and `headers` | `engine-probed` with the `status` and `size` once the first byte comes, or an `error` |
| | `stream-problem` (`noPeers`, `noMetadata` or `unavailable`; it keeps trying), `stream-failed` with a `reason`, `stream-corrupt` (bytes already read were wrong, so the player should load again) |

A `vpn` is `{"kind": "wireguard", "config"}` with a `.conf`'s text, or `{"kind": "network", "name"}` for an adapter. An optional `managedDevice` identifies the device's provisioned WireGuard peer. A route change closes active streams and waits for outstanding route operations to finish; stale asynchronous stream completions are discarded. Previously authorised operations can finish during that drain, so this is not an instantaneous system-wide packet filter. An invalid WireGuard configuration prevents new engine connections rather than falling back to a direct route.

The apps' own consumers, such as downloads, call `Host::hold` with a torrent or usenet release instead. It answers with a loopback address that serves only verified bytes and stays open until `release`, whatever the page sends. When the release holds several files and names none, the host posts the list to the hold's `choose` address as `{"Files": [{"Name", "Size"}]}` and plays the `Index` it answers with, or the largest file without one. A hold can also carry `managedDevice`; the host rejects it unless the current WireGuard settings carry the same identifier. Persist it with the download so a different account's route cannot resume it.

## How torrents stream

### Starting a stream

A stream starts from a magnet, an info hash or a `.torrent`. Peers come from trackers (HTTP and UDP), the DHT, peer exchange, local service discovery and the sources given, and web seeds (servers holding the files) take part as peers holding every piece. Metadata comes from peers when only a hash was given. The file is chosen by index, by name, or as the only main video in the torrent (a video at least a tenth the size of the largest); when there are several and nothing says which, the host asks the app.

Connections open over TCP. A peer that closes on a plaintext handshake is retried at once with message stream encryption, one TCP doesn't reach is retried over uTP, and a peer behind NAT can be introduced through one both are connected to, both sides opening uTP at once (hole punching). The router can be asked to forward the listening port by PCP, NAT-PMP or UPnP, and to let peers through its IPv6 firewall.

### What gets fetched

The scheduler works from where readers are, most pressing first: the newest reader's next few seconds, the file's end until it has been fetched once (players read an index there), other readers' next seconds, then read-ahead at the stream's bitrate. Urgent blocks go to the peer that would deliver them first among those with a proven rate. A block a reader will reach before its peer can deliver it is also asked of a peer that would deliver it clearly sooner.

Every piece is verified before a reader sees it (SHA-1 for v1, merkle trees for v2, with v2 piece layers fetched from peers when a magnet lacks them). A piece that fails its hash bans the peers whose blocks were wrong, and a reader that was already given bad bytes is told to load the stream again.

### Memory, disk and parking

Piece data in memory stays within one budget across torrents. When it's full, pieces farthest from every reader go first, and slow peers that have had time to prove themselves are dropped. With a disk cache, verified pieces are written as they arrive, so seeking back or playing again reads from disk. The torrents not parked share it evenly.

A torrent with no stream for 90 seconds parks: its connections and memory go, while its metadata, the peers it knows and its cached pieces stay, so opening it again starts warm. Only so many torrents hold connections at once. Opening one more parks the least recently used one without a stream.

### Seeding

While a stream plays, the engine uploads tit for tat. Every 10 seconds it unchokes the peers sending it the most, plus one at random that changes every 30 seconds. While a stream is struggling, only peers that send are unchoked. Once nothing more is wanted, it favours the peers taking the most. Uploads share one rate cap across torrents. The default depends on the device: none on TVs, 256 KiB/s on phones, 2 MiB/s on desktops, no cap on servers.

A downloaded torrent seeds once complete, until it reaches its ratio or time goal; with neither set, it stops when idle. On a server, torrents with cached pieces can go on seeding without a stream. Private torrents use only their own trackers: no DHT, peer exchange, local discovery or added trackers.

### What it keeps

With a state folder, the engine keeps each torrent's metadata, the peers that sent good pieces and how playing it went last time (played, struggled, no peers, no metadata, unavailable or bad data). Scrapes report that alongside tracker counts, so a client can rank sources by what happened here as well as by seeders.

## How usenet releases stream

### Providers and connections

A single reactor thread drives every connection with nonblocking sockets and an unbuffered TLS client, so a connection costs a socket and its buffers rather than a thread. Each provider has its own connection count, priority, backup flag and pipeline depth (commands in flight per connection, replies matched in order). Connections open as work needs them, send a keepalive after 30 seconds idle and close after 60.

Work is queued per provider by class: playback first, then imports and other work someone waits for, then background checks, which use at most three quarters of the connections. When playback and other work both wait, the other work still gets a share of turns, so it isn't starved.

Each article goes to its providers in order. Primaries go first, then backups, and within each, healthy providers before tripped ones, ranked by priority, how much of the content each has been missing, and measured speed. A provider that answers "no such article" for much of one release moves behind the others for that release only, and comes back once it serves nearly everything again. The thresholds differ on the way down and the way back up, so it doesn't flap as playback crosses runs of missing and present articles.

### Failing fast

Things that can't succeed stop early, and things that will recover aren't given up on:

- An article every provider answered missing is remembered for a minute, so readers and the census don't ask again.
- A connection that fails five times with no answer in between rests its provider for 30 seconds, and the provider's queued work goes elsewhere.
- A sign-in refused with credentials that never worked stays refused until the settings change. One refused after working is retried after a minute, then five times longer each time, up to five minutes.
- A server that says the account is full holds the connection count at what's open, then raises it one step every 5 seconds.
- Work waiting 20 seconds for a provider with no usable connection moves on to the next.
- A reply with no byte for 30 seconds, or an article not whole 30 seconds after its command reached the front, closes the connection; the article gets one more try on the same provider, then the next.
- An article that times out everywhere twice, while the same providers keep serving others, is taken as lost rather than waited on.
- An import ends as soon as its first few articles are gone everywhere and none arrive, or after 60 seconds without any article.
- A census that finds nearly every article it has checked missing calls the post dead, and the import fails at once rather than when playback reaches the damage.
- A census whose checks go unanswered 50 times in a row stops: the providers are gone.

### Importing a release

An import works out what each posted file is and where every playable file's bytes are, from as few articles as possible. Every article that arrives re-derives what's still needed from what's in hand, so whatever doesn't wait on another answer is asked for at once.

- Names come from the subject when it says what the file is, else from the yEnc name every article repeats, else from the PAR2 index (an exact length, or the MD5 of the file's first 16 KiB). Random-looking names that hide the title are recognised as such.
- Files are typed by their first bytes first, then continuation volumes by their names, then by extension.
- RAR 4, RAR 5 and 7z sets are grouped by name or by what their heads say, including sets posted with wrong volume numbers, archives inside archives and raw splits of one file. Encrypted archives open with a password: AES-128 for RAR 4, AES-256 with PBKDF2 for RAR 5, and 7z AES.
- Each file's last article gives its exact size (and RAR 5's quick-open copies), and its first bytes give its type, so most imports read a few articles per file. Volumes are placed by the geometry of the volumes around them, and a placed volume's head is checked before any of its bytes are served.
- A Blu-ray or DVD, posted as an image (on its own or inside archives) or as its folders, is listed as its titles in place of the image or folders: the film, or each episode of a TV disc, read from its UDF file system and its playlists, or its title sets for a DVD. Its other playlists or title sets of a minute or more go in an `Extras` folder, named with how long each plays on a Blu-ray, and with the disc's name when other images share its folder. An image's file system costs a round of articles at import, and a Blu-ray's playlists one more. Imports can list discs as posted instead, for players that mount images.

The best playable file's first article stays in memory, so a player's first read is answered at once. An imported release is kept on disk as its NZB plus what reading its files needs, so opening it again or restarting the engine never imports it again. A kept release that doesn't match or can't be read is imported again from its NZB.

### Reading for a player

Each request gets a reader that fetches ahead of it, in order from where it reads. At most a window of articles is in flight (32 by default), and what's in flight and in hand together stays between a few articles and two windows, growing with what the request has taken since its last seek. A player's probes of a file's header or index never fetch more than a few articles, while one that keeps reading after a seek ramps up within a few round trips. The article at the read position is always fetched, so what's held further ahead can't stall it. While every reader is well ahead and nothing waits, the reactor rests between socket reads so each wakeup reads more.

Article bytes live in one memory budget. Buffers are mapped from the OS, reused while the engine is busy and given back after 5 minutes without a request (a minute in the apps). With a disk cache, articles are written one after another into slab files, past the page cache where the filesystem allows, each with its id, part and checksum, checked when read back. Articles no reader holds then stay in memory only up to 16 MiB, since the disk has them. When the cache is full, its oldest slab is emptied for new articles, and an article read back from the half emptied next is written again, so what's in use stays. A restart picks up what it held.

Plain, archived, nested and encrypted files all read the same way, through their layout: decryption works on any range by starting one cipher block earlier. TLS uses rustls; on 32-bit ARM, ChaCha20 is offered first, since those builds have no hardware AES. yEnc decoding and its CRC run in one SIMD pass per read.

### The census

The census checks whether a release's articles are still on the providers, so damage is known before playback reaches it. It asks for every data article (PAR2 files aside), in an order where any prefix is a uniform sample:

- The first articles of the first and last few files go first, as they decide whether a player can start.
- Each "missing" answer is confirmed by fetching the article.
- The run around a confirmed miss is measured as soon as it's found: forward one article at a time, then in growing steps, then bisecting back.
- A provider whose availability answers claim articles it can't deliver is caught by spot fetches and left out of the evidence. When no provider's answers can be trusted, a few articles are fetched instead.

An import starts its census at once, 40 checks at a time. When the import ends, it waits up to a set budget for a verdict. A release whose best file is damaged past what padding covers, or whose sample projects that with enough confirmed misses, fails as missing. Otherwise the import returns and the census carries on in the background, 12 checks at a time, only on connections nothing else needs. A finished census marks the release clean, degraded (with the files it has damaged) or failed. Its holes are kept with the release, so playback pads known holes without asking the providers again. A check can be run again in full, or as a spot check of a number of articles that turns into a full check if it finds damage. With `repair` on, a census counts damage up to the recovery blocks the volumes' names declare rather than stopping once it fails the release.

### Damage

An article no provider can give is served as zeros if its file can take it: runs of at most 4 articles, at most 64 articles, 48 MiB and 2% of the file in all, and nothing where its container keeps what a player needs to start: Matroska's headers up to its Tracks, MP4's `ftyp` and `moov` boxes, AVI's headers, and the first article of any other file. MPEG transport and program streams repeat theirs, so they have none. Past that, the file fails rather than plays broken. Articles that decode to all zeros are counted too, since runs of them are what a torrent's missing pieces look like when posted.

Zeros make most Matroska demuxers stop, so for `.mkv` files the padded bytes are rewritten as they're served:

- Zeros inside an element whose header survived stay, except a block's first payload byte, which becomes a valid track number.
- From the first element boundary inside the damage, Void elements span each enclosing element to its end.
- Damage that outlives its Cluster becomes one Void up to the next valid Cluster, looked for up to 16 MiB ahead.

The output is always exactly as long as the input, with the original bytes riding through as Void payload, so overlapping range requests agree. Readers of one file share where Voids were placed, so a player that jumps to the next Cluster gets the same bytes.

### Repairing with PAR2

A release posted with PAR2 recovery volumes can have its lost articles rebuilt. A repair runs when asked for or, with `repair` on, when a census or playback finds lost articles in a file a player reads. One runs at a time; the rest wait.

A repair without a full census checks every article first, so it knows each lost slice. It then reads the files the set covers, folds them into one row per lost slice (SIMD GF(2^16) multiply-adds), solves the lost slices from as many recovery blocks, checks them against their MD5s and keeps them as articles, served before any provider is asked. The rows take their memory from the usenet memory budget, at most half of it. When they don't fit, each slice is rebuilt a window at a time over several passes, each reading only the articles its window touches. A repair fails before reading the release when it has more lost slices than recovery blocks, or would need windows narrower than an article, which names the memory it needs.

Volumes declare their recovery blocks in their names (`vol00+16`), or, when no name does, are counted by their size. Lost articles inside the PAR2 files read as zeros, which only costs the packets they held. Rebuilt articles count as present to censuses, streams opened before the repair are closed, and holes reached before it ends pad as before.

## The repository

The protocol crates have no I/O of their own. They take what happened (bytes, datagrams, resolved names, the time) and return what to do next, so they run the same under a test clock as under a real one. The engine crates are the drivers that own the sockets and threads.

| Crate | What it holds |
| --- | --- |
| `torrent` | BitTorrent without I/O: trackers, DHT, peer exchange, local discovery, metadata from peers, web seeds, the wire protocol with encryption and uTP, v1, v2 and hybrid torrents, piece verification, and the scheduler that decides which block to ask which peer for, steered by where each reader is. |
| `torrent-engine` | Its driver: one thread for every socket, worker threads for hashing, name lookups, HTTP trackers and web seeds, the disk cache, and blocking readers for players. |
| `usenet` | Usenet without I/O: NZBs, NNTP, yEnc articles, provider connections and failover, importing a release (posted files, archives, where each playable file's bytes are), reading files for players, the census, damage rules, PAR2 and the Matroska rewriter. |
| `usenet-engine` | Its driver: one reactor thread for every provider connection, a disk cache thread, imports on the caller's thread, PAR2 repairs, and readers for players. |
| `yenc` | yEnc decoding and CRC32 with SIMD for x86 (SSE2 to AVX-512 VBMI2), AArch64 and 32-bit ARM NEON, chosen at run time. |
| `gf16` | PAR2's GF(2^16): multiplying regions of words into rows with SIMD for x86 (AVX2, GFNI, AVX-512) and AArch64 NEON, chosen at run time. |
| `stream` | Serves a file that is still arriving over HTTP with range requests, whatever the bytes come from. |
| `net` | How traffic leaves (straight out, from one network, through SOCKS5 or WireGuard), and the sockets, name lookups, HTTP and router port mapping on that route. |
| `wireguard` | A WireGuard client without I/O: the handshake, transport encryption and timers. |
| `host` | Runs both engines inside the AIOStreams apps, with JSON messages each way. |
| `engine` | The `aiostreams-engine` program. |
| `nntp-server` | An NNTP server for tests: serves posted files, can shape, delay, drop and corrupt, and can record from a real provider. |
| `torrent-sim` | Plays streams through the torrent core against simulated swarms on a virtual clock. |

## Testing

`cargo test` runs each crate's tests. The fetch tests run the usenet engine against in-process `nntp-server`s over TLS, with faults, failover, pipelining, connection limits, stalls and a disk cache restart.

`nntp-server` serves files posted into a store, as a stand-in for a provider:

```sh
nntp-server post <file>... --store <dir> --nzb <out.nzb> [--part <size>]
nntp-server serve --store <dir> [--listen 127.0.0.1:1119] [--tls] [--user U --pass P] [--max-conns N]
    [--latency MS] [--jitter MS] [--miss-latency MS] [--rate SIZE] [--total-rate SIZE]
    [--missing FRACTION] [--missing-ids FILE] [--stat-lies] [--corrupt FRACTION]
    [--stall FRACTION --stall-ms MS] [--drop FRACTION] [--upstream-env PREFIX]
nntp-server probe --upstream-env PREFIX --nzb <file.nzb>
```

`--latency`, `--rate` and `--total-rate` shape it like a real provider, and the fault flags drop, corrupt, stall or hide articles. `--stat-lies` answers availability checks for articles it won't deliver. `--upstream-env` serves what a real provider has and records it, so a release can be replayed offline.

`torrent-sim` plays streams through the torrent core against simulated swarms on a virtual clock. The same seed gives the same run, so a change to the scheduler can be compared run for run.

## Licence

AGPL-3.0-only, except the `yenc` and `gf16` crates, which are MIT. `yenc` is a port of [rapidyenc](https://github.com/animetosho/rapidyenc), which is public domain (CC0 where that isn't recognised); its x86 CRC folding comes from zlib-ng and stays under the Zlib licence, whose notice is kept in `crates/yenc/src/crc/x86.rs`.
