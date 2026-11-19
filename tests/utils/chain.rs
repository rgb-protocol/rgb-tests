use super::*;

static INIT: Once = Once::new();

pub static INDEXER: OnceLock<Indexer> = OnceLock::new();

#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub enum Indexer {
    Electrum,
    #[default]
    Esplora,
}

impl fmt::Display for Indexer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", format!("{self:?}").to_lowercase())
    }
}

pub fn initialize() {
    INIT.call_once(|| {
        // The electrum client installs the default rustls crypto provider the first time
        // it opens a TLS connection, checking whether one is already set and installing
        // one in two separate steps. Two tests connecting at the same time can both pass
        // the check, and the one that loses the install then fails. Install the provider
        // here instead, where this Once runs it before any test gets to connect.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

        INDEXER.get_or_init(|| match std::env::var("INDEXER") {
            Ok(val) if val.to_lowercase() == Indexer::Esplora.to_string() => Indexer::Esplora,
            Ok(val) if val.to_lowercase() == Indexer::Electrum.to_string() => Indexer::Electrum,
            Err(VarError::NotPresent) => Indexer::Esplora,
            _ => {
                panic!("invalid indexer. possible values: `esplora` (default), `electrum`")
            }
        });
        if std::env::var("SKIP_INIT").is_ok() {
            println!("skipping services initialization");
            return;
        }
        let profile = INDEXER.get().unwrap().to_string();
        // Each test binary of a `cargo test` run would otherwise restart the services,
        // which costs more than the tests of some of the binaries. Let the first binary
        // of a run start them and the others reuse what it started.
        let run_file = PathBuf::from(TEST_DATA_DIR).join(".test-run");
        let run_id = _cargo_run_id().map(|id| format!("{id} {profile}"));
        let started_by_this_run = match &run_id {
            Some(run_id) => {
                std::fs::read_to_string(&run_file).ok().as_deref() == Some(run_id.as_str())
            }
            None => false,
        };
        if started_by_this_run {
            println!("test services already started by this test run");
        } else {
            let start_services_file = PathBuf::from("tests").join("start_services.sh");
            println!("starting test services...");
            let output = Command::new(start_services_file)
                .env("PROFILE", &profile)
                .output()
                .expect("failed to start test services");
            if !output.status.success() {
                println!("{output:?}");
                panic!("failed to start test services");
            }
            if let Some(run_id) = &run_id {
                std::fs::write(&run_file, run_id).expect("failed to write the test run file");
            }
        }
        (INSTANCE_1..=INSTANCE_3).for_each(_wait_indexer_sync);
    });
}

/// Identifier of the `cargo test` run this test binary belongs to, if there is one.
///
/// Cargo runs the test binaries of a run one at a time as its own children, so the PID
/// of the parent process, paired with its start time to rule out a recycled PID, tells
/// the binaries of one run apart from those of every other run. A test binary executed
/// directly has no run to share a service startup with, hence no identifier.
fn _cargo_run_id() -> Option<String> {
    let mut sys = sysinfo::System::new();
    let pid = sysinfo::get_current_pid().ok()?;
    sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), false);
    let parent_pid = sys.process(pid)?.parent()?;
    sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[parent_pid]), false);
    let parent = sys.process(parent_pid)?;
    if !parent.name().to_string_lossy().starts_with("cargo") {
        return None;
    }
    Some(format!("{parent_pid} {}", parent.start_time()))
}

static MINER: Lazy<RwLock<Miner>> = Lazy::new(|| {
    RwLock::new(Miner {
        no_mine_count: 0,
        force_mine_waiters: 0,
    })
});

#[derive(Clone, Debug)]
pub struct Miner {
    no_mine_count: u32,
    force_mine_waiters: u32,
}

fn _service_base_name() -> String {
    match INDEXER.get().unwrap() {
        Indexer::Electrum => "bitcoind",
        Indexer::Esplora => "esplora",
    }
    .to_string()
}

fn _bitcoin_cli_cmd(instance: u8, args: Vec<&str>) -> String {
    let compose_file = PathBuf::from("tests").join("compose.yaml");
    let mut bitcoin_cli = vec![
        s!("-f"),
        compose_file.to_string_lossy().to_string(),
        s!("exec"),
        s!("-T"),
    ];
    let service_name = format!("{}_{instance}", _service_base_name());
    match INDEXER.get().unwrap() {
        Indexer::Electrum => bitcoin_cli.extend(vec![
            "-u".to_string(),
            "blits".to_string(),
            service_name,
            "bitcoin-cli".to_string(),
            "-regtest".to_string(),
        ]),
        Indexer::Esplora => bitcoin_cli.extend(vec![service_name, "cli".to_string()]),
    };
    #[cfg(not(target_os = "windows"))]
    let output = unsafe {
        Command::new("docker")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .arg("compose")
            .args(bitcoin_cli)
            .args(&args)
            .pre_exec(|| {
                // prevent child from getting SIGINT/SIGTERM)
                match unistd::setpgid(Pid::from_raw(0), Pid::from_raw(0)) {
                    Ok(_) => Ok(()),
                    Err(e) => panic!("setpgid failed: {e}"),
                }
            })
            .output()
            .unwrap_or_else(|_| panic!("failed to call bitcoind with args {args:?}"))
    };
    #[cfg(target_os = "windows")]
    let output = Command::new("docker")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .arg("compose")
        .args(bitcoin_cli)
        .args(&args)
        .output()
        .unwrap_or_else(|_| panic!("failed to call bitcoind with args {args:?}"));
    if !output.status.success() {
        println!("{output:?}");
        panic!("failed to get succesful output with args {args:?}");
    }
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

impl Miner {
    fn mine(&self, instance: u8, blocks: u32) -> bool {
        if self.no_mine_count > 0 {
            return false;
        }
        self.force_mine(instance, blocks)
    }

    fn force_mine(&self, instance: u8, blocks: u32) -> bool {
        _bitcoin_cli_cmd(
            instance,
            vec!["-rpcwallet=miner", "-generate", &blocks.to_string()],
        );
        _wait_indexer_sync(instance);
        true
    }

    fn force_mine_txs(&self, instance: u8, txs: &[Tx]) {
        let address = _bitcoin_cli_cmd(instance, vec!["-rpcwallet=miner", "getnewaddress"]);
        let txs = txs
            .iter()
            .map(|tx| format!("\"{tx:x}\""))
            .collect::<Vec<_>>()
            .join(",");
        _bitcoin_cli_cmd(
            instance,
            vec!["generateblock", &address, &format!("[{txs}]")],
        );
        _wait_indexer_sync(instance);
    }

    fn stop_mining(&mut self) {
        self.no_mine_count += 1;
    }

    fn resume_mining(&mut self) {
        if self.no_mine_count > 0 {
            self.no_mine_count -= 1;
        }
    }
}

pub fn mine(resume: bool) {
    mine_custom(resume, INSTANCE_1, 1);
}

pub fn mine_custom(resume: bool, instance: u8, blocks: u32) {
    let t_0 = OffsetDateTime::now_utc();
    if resume {
        resume_mining();
    }
    loop {
        if (OffsetDateTime::now_utc() - t_0).as_seconds_f32() > 120.0 {
            println!("forcibly breaking mining wait");
            resume_mining();
        }
        let mined = MINER.read().as_ref().unwrap().mine(instance, blocks);
        if mined {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

pub fn mine_but_no_resume() {
    mine_but_no_resume_custom(INSTANCE_1, 1);
}

pub fn mine_but_no_resume_custom(instance: u8, blocks: u32) {
    let t_0 = OffsetDateTime::now_utc();
    loop {
        if (OffsetDateTime::now_utc() - t_0).as_seconds_f32() > 120.0 {
            println!("forcibly breaking mining wait");
            resume_mining();
        }
        let miner = MINER.write().unwrap();
        if miner.no_mine_count <= 1 {
            miner.force_mine(instance, blocks);
            break;
        }
        drop(miner);
        std::thread::sleep(Duration::from_millis(500));
    }
}

pub fn stop_mining() {
    MINER.write().unwrap().stop_mining()
}

pub fn stop_mining_when_alone() {
    let t_0 = OffsetDateTime::now_utc();
    loop {
        if (OffsetDateTime::now_utc() - t_0).as_seconds_f32() > 120.0 {
            println!("forcibly breaking stop wait");
            stop_mining();
        }
        let mut miner = MINER.write().unwrap();
        if miner.no_mine_count == 0 {
            miner.stop_mining();
            break;
        }
        drop(miner);
        std::thread::sleep(Duration::from_millis(500));
    }
}

pub fn resume_mining() {
    MINER.write().unwrap().resume_mining()
}

/// Mine a block containing exactly `txs`, whatever the mempool holds (e.g. a TX evicted by a
/// higher-fee replacement).
///
/// The caller must have called `stop_mining` beforehand, so that nobody mines a conflicting TX
/// first. This waits until every other test keeping mining stopped is also waiting here, mines
/// the block and then resumes mining.
pub fn mine_txs(txs: &[Tx]) {
    {
        let mut miner = MINER.write().unwrap();
        assert!(
            miner.no_mine_count > 0,
            "mine_txs requires the caller to stop mining first"
        );
        miner.force_mine_waiters += 1;
    }
    let t_0 = OffsetDateTime::now_utc();
    loop {
        let miner = MINER.read().unwrap();
        if miner.no_mine_count <= miner.force_mine_waiters {
            miner.force_mine_txs(INSTANCE_1, txs);
            break;
        }
        drop(miner);
        if (OffsetDateTime::now_utc() - t_0).as_seconds_f32() > 120.0 {
            panic!("other tests keep mining stopped");
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    let mut miner = MINER.write().unwrap();
    miner.force_mine_waiters -= 1;
    miner.resume_mining();
}

/// Mine a block whose only transaction is the coinbase paying its reward to `address`, and
/// return that coinbase transaction. Every coinbase has exactly one input, whose previous output
/// is the null outpoint (all-zero txid, vout `0xFFFFFFFF`), so the returned transaction is a
/// real, mined witness that spends the null outpoint.
pub fn mine_empty_block_to(instance: u8, address: &str) -> Transaction {
    let out = _bitcoin_cli_cmd(instance, vec!["generateblock", address, "[]"]);
    let block_hash = serde_json::from_str::<serde_json::Value>(&out).unwrap()["hash"]
        .as_str()
        .unwrap()
        .to_string();
    let block = _bitcoin_cli_cmd(instance, vec!["getblock", &block_hash, "2"]);
    let coinbase_hex = serde_json::from_str::<serde_json::Value>(&block).unwrap()["tx"][0]["hex"]
        .as_str()
        .unwrap()
        .to_string();
    _wait_indexer_sync(instance);
    let bytes = Vec::<u8>::from_hex(&coinbase_hex).unwrap();
    bitcoin::consensus::deserialize(&bytes).unwrap()
}

fn _get_connection_tuple() -> Vec<(u8, String)> {
    let serive_base_name = _service_base_name();
    vec![
        (INSTANCE_3, format!("{serive_base_name}_{INSTANCE_2}:18444")),
        (INSTANCE_2, format!("{serive_base_name}_{INSTANCE_3}:18444")),
    ]
}

pub fn connect_reorg_nodes() {
    for (instance, node_addr) in _get_connection_tuple() {
        _bitcoin_cli_cmd(instance, vec!["addnode", &node_addr, "onetry"]);
    }
    let t_0 = OffsetDateTime::now_utc();
    loop {
        if (OffsetDateTime::now_utc() - t_0).as_seconds_f32() > 20.0 {
            panic!("nodes are not syncing with each other")
        }
        let height_2 = get_height_custom(INSTANCE_2);
        let height_3 = get_height_custom(INSTANCE_3);
        if height_2 == height_3 {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

pub fn disconnect_reorg_nodes() {
    for (instance, node_addr) in _get_connection_tuple() {
        _bitcoin_cli_cmd(instance, vec!["disconnectnode", &node_addr]);
    }
}

pub fn get_height() -> u32 {
    get_height_custom(INSTANCE_1)
}

pub fn get_height_custom(instance: u8) -> u32 {
    _bitcoin_cli_cmd(instance, vec!["getblockcount"])
        .parse::<u32>()
        .expect("could not parse blockcount")
}

pub fn indexer_url(instance: u8, network: Network) -> String {
    match (INDEXER.get().unwrap(), network, instance) {
        (Indexer::Electrum, Network::Bitcoin, _) => ELECTRUM_MAINNET_URL,
        (Indexer::Electrum, Network::Regtest, INSTANCE_1) => &ELECTRUM_1_REGTEST_URL,
        (Indexer::Electrum, Network::Regtest, INSTANCE_2) => &ELECTRUM_2_REGTEST_URL,
        (Indexer::Electrum, Network::Regtest, INSTANCE_3) => &ELECTRUM_3_REGTEST_URL,
        (Indexer::Esplora, Network::Bitcoin, _) => ESPLORA_MAINNET_URL,
        (Indexer::Esplora, Network::Regtest, INSTANCE_1) => &ESPLORA_1_REGTEST_URL,
        (Indexer::Esplora, Network::Regtest, INSTANCE_2) => &ESPLORA_2_REGTEST_URL,
        (Indexer::Esplora, Network::Regtest, INSTANCE_3) => &ESPLORA_3_REGTEST_URL,
        _ => unreachable!(),
    }
    .to_string()
}

pub enum IndexerClient {
    Electrum(Box<ElectrumClient>),
    Esplora(Box<EsploraClient>),
}

pub fn get_indexer_client(indexer_url: &str) -> IndexerClient {
    match INDEXER.get().unwrap() {
        Indexer::Electrum => {
            IndexerClient::Electrum(Box::new(ElectrumClient::new(indexer_url).unwrap()))
        }
        Indexer::Esplora => IndexerClient::Esplora(Box::new(EsploraClient::from_builder(
            EsploraBuilder::new(indexer_url),
        ))),
    }
}

pub fn get_resolver(indexer_url: &str) -> AnyResolver {
    match INDEXER.get().unwrap() {
        Indexer::Electrum => AnyResolver::electrum_blocking(indexer_url, None).unwrap(),
        Indexer::Esplora => {
            AnyResolver::esplora_blocking(EsploraBuilder::new(indexer_url)).unwrap()
        }
    }
}

/// URL of the Bitcoin Core RPC of the regtest node for the given `instance`.
///
/// Only available under the `electrum` profile, whose bitcoind nodes expose their RPC.
pub fn bitcoind_url(instance: u8) -> String {
    match instance {
        INSTANCE_1 => *BITCOIND_1_REGTEST_URL,
        INSTANCE_2 => *BITCOIND_2_REGTEST_URL,
        INSTANCE_3 => *BITCOIND_3_REGTEST_URL,
        _ => unreachable!(),
    }
    .to_string()
}

/// Credentials the bitcoind test image accepts by default.
fn bitcoind_auth() -> BitcoindAuth {
    BitcoindAuth::UserPass("user".to_string(), "default_password".to_string())
}

/// [`AnyResolver`] backed by the Bitcoin Core RPC of the regtest node for `instance`.
pub fn get_bitcoind_resolver(instance: u8) -> AnyResolver {
    AnyResolver::bitcoind_blocking(&bitcoind_url(instance), bitcoind_auth()).unwrap()
}

/// [`AnyResolver`] backed by the regtest node which runs without a transaction index.
///
/// It follows the chain of [`INSTANCE_1`], so it sees the same blocks, but it can only
/// serve block headers: see `BitcoindClient`.
pub fn get_bitcoind_no_txindex_resolver() -> AnyResolver {
    AnyResolver::bitcoind_blocking(&BITCOIND_NO_TXINDEX_REGTEST_URL, bitcoind_auth()).unwrap()
}

/// [`BitcoindClient`] for the given RPC URL, to reach the methods [`AnyResolver`] hides.
pub fn get_bitcoind_client(url: &str) -> BitcoindClient {
    BitcoindClient::new(BitcoindRpc::new(url, bitcoind_auth()).unwrap())
}

fn _wait_indexer_sync(instance: u8) {
    let t_0 = OffsetDateTime::now_utc();
    let blockcount = get_height_custom(instance);
    loop {
        std::thread::sleep(Duration::from_millis(100));
        let url = &indexer_url(instance, Network::Regtest);
        match get_indexer_client(url) {
            IndexerClient::Electrum(client) => {
                if client.block_header(blockcount as usize).is_ok() {
                    break;
                }
            }
            IndexerClient::Esplora(client) => {
                if client.get_block_hash(blockcount).is_ok() {
                    break;
                }
            }
        }
        if (OffsetDateTime::now_utc() - t_0).as_seconds_f32() > 25.0 {
            panic!("indexer not syncing with bitcoind");
        }
    }
}

fn _send_to_address(address: &str, sats: Option<u64>, instance: u8) -> String {
    let sats = Sats::from_sats(sats.unwrap_or(100_000_000));
    let btc = format!("{}.{:0>8}", sats.btc_floor(), sats.sats_rem());
    _bitcoin_cli_cmd(
        instance,
        vec!["-rpcwallet=miner", "sendtoaddress", address, &btc],
    )
}

pub fn fund_wallet(address: String, sats: Option<u64>, instance: u8) -> String {
    let txid = _send_to_address(&address, sats, instance);
    mine_custom(false, instance, 1);
    txid
}
