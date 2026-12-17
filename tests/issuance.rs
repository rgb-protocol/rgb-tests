pub mod utils;

use rstest_reuse::{self, *};
use utils::*;

#[template]
#[rstest]
#[case(DescriptorType::Wpkh)]
#[case(DescriptorType::Tr)]
fn descriptor(#[case] wallet_desc: DescriptorType) {}

#[apply(descriptor)]
fn issue_nia(wallet_desc: DescriptorType) {
    println!("wallet_desc {wallet_desc:?}");

    initialize();

    let mut wallet = BpTestWallet::with_descriptor(&wallet_desc);

    let issued_supply = 999;
    let ticker = "TCKR";
    let name = "asset name";
    let precision = 2;
    let details = Some("some details");
    let terms_text = "Ricardian contract";
    let terms_media_fpath = Some(MEDIA_FPATH);
    let asset_info = AssetInfo::nia(
        ticker,
        name,
        precision,
        details,
        terms_text,
        terms_media_fpath,
        vec![issued_supply],
    );
    let contract_id = wallet.issue_with_info(asset_info, vec![], None, None);

    let contract = wallet.contract_wrapper::<NonInflatableAsset>(contract_id);
    let spec = contract.spec();
    assert_eq!(spec.ticker.to_string(), ticker.to_string());
    assert_eq!(spec.name.to_string(), name.to_string());
    assert_eq!(spec.precision.decimals(), precision);
    let terms = contract.contract_terms();
    assert_eq!(terms.text.to_string(), terms_text.to_string());
    let terms_media = terms.media.unwrap();
    assert_eq!(terms_media.ty.to_string(), "image/jpeg");
    assert_eq!(
        terms_media.digest.to_string(),
        "02d2cc5d7883885bb7472e4fe96a07344b1d7cf794cb06943e1cdb5c57754d8a"
    );
    assert_eq!(contract.total_issued_supply().value(), issued_supply);

    let allocations = wallet.contract_fungible_allocations(contract_id, false);
    assert_eq!(allocations.len(), 1);
    let allocation = allocations[0];
    assert_eq!(allocation.state, Amount::from(issued_supply));
}

#[apply(descriptor)]
fn reopen_persists_issued_state(wallet_desc: DescriptorType) {
    println!("wallet_desc {wallet_desc:?}");

    initialize();

    let mut wallet = BpTestWallet::with_descriptor(&wallet_desc);

    let issued_supply = 777;
    let asset_info = AssetInfo::nia(
        "TCKR",
        "asset name",
        2,
        Some("some details"),
        "Ricardian contract",
        Some(MEDIA_FPATH),
        vec![issued_supply],
    );
    let contract_id = wallet.issue_with_info(asset_info, vec![], None, None);

    // State as seen by the live (still-open) connection.
    let before = wallet.contract_fungible_allocations(contract_id, false);
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].state, Amount::from(issued_supply));

    // Drop the live SQLite connection and re-open the database from disk in a
    // fresh connection. If writes weren't actually committed to disk, the
    // reopened stock would not see the contract at all.
    wallet.reload_stock();

    // The contract and its computed state must survive the reload unchanged.
    let contract = wallet.contract_wrapper::<NonInflatableAsset>(contract_id);
    assert_eq!(contract.total_issued_supply().value(), issued_supply);

    let after = wallet.contract_fungible_allocations(contract_id, false);
    assert_eq!(after.len(), before.len());
    assert_eq!(after[0].state, before[0].state);
    assert_eq!(after[0].seal, before[0].seal);
    assert_eq!(after[0].opout, before[0].opout);
}

#[apply(descriptor)]
fn issue_uda(wallet_desc: DescriptorType) {
    println!("wallet_desc {wallet_desc:?}");

    initialize();

    let mut wallet = BpTestWallet::with_descriptor(&wallet_desc);

    let ticker = "TCKR";
    let name = "asset name";
    let details = Some("some details");
    let terms_text = "Ricardian contract";
    let terms_media_fpath = Some(MEDIA_FPATH);
    let data = vec![1u8, 3u8, 9u8];
    let preview_ty = "image/jpeg";
    let token_data_preview = EmbeddedMedia {
        ty: MediaType::with(preview_ty),
        data: Confined::try_from(data.clone()).unwrap(),
    };
    let proof = vec![2u8, 4u8, 6u8, 10u8];
    let token_data_reserves = ProofOfReserves {
        utxo: Outpoint::from_str(FAKE_TXID).unwrap(),
        proof: Confined::try_from(proof.clone()).unwrap(),
    };
    let token_data_ticker = "TDTCKR";
    let token_data_name = "token data name";
    let token_data_details = "token data details";
    let token_data_attachment = attachment_from_fpath(MEDIA_FPATH);
    let mut token_data_attachments = BTreeMap::new();
    for (idx, attachment_fpath) in ["README.md", "Cargo.toml"].iter().enumerate() {
        token_data_attachments.insert(idx as u8, attachment_from_fpath(attachment_fpath));
    }
    let token_data = uda_token_data(
        token_data_ticker,
        token_data_name,
        token_data_details,
        token_data_preview.clone(),
        token_data_attachment.clone(),
        token_data_attachments.clone(),
        token_data_reserves.clone(),
    );
    let asset_info = AssetInfo::uda(
        ticker,
        name,
        details,
        terms_text,
        terms_media_fpath,
        token_data,
    );
    let contract_id = wallet.issue_with_info(asset_info, vec![], None, None);

    let contract = wallet.contract_wrapper::<UniqueDigitalAsset>(contract_id);
    let spec = contract.spec();
    assert_eq!(spec.ticker.to_string(), ticker.to_string());
    assert_eq!(spec.name.to_string(), name.to_string());
    assert_eq!(spec.precision.decimals(), 0);
    let terms = contract.contract_terms();
    assert_eq!(terms.text.to_string(), terms_text.to_string());
    let terms_media = terms.media.unwrap();
    assert_eq!(terms_media.ty.to_string(), "image/jpeg");
    assert_eq!(
        terms_media.digest.to_string(),
        "02d2cc5d7883885bb7472e4fe96a07344b1d7cf794cb06943e1cdb5c57754d8a"
    );
    let token_data = contract.token_data();
    assert_eq!(token_data.index, TokenIndex::from(0));
    assert_eq!(token_data.ticker.unwrap().to_string(), token_data_ticker);
    assert_eq!(token_data.name.unwrap().to_string(), token_data_name);
    assert_eq!(token_data.details.unwrap().to_string(), token_data_details);
    assert_eq!(token_data.preview.unwrap(), token_data_preview);
    assert_eq!(token_data.media.unwrap(), token_data_attachment);
    assert_eq!(
        token_data.attachments.to_unconfined(),
        token_data_attachments
    );
    assert_eq!(token_data.reserves.unwrap(), token_data_reserves);

    let allocations = wallet.contract_data_allocations(contract_id);
    assert_eq!(allocations.len(), 1);
    let allocation = &allocations[0];
    assert_eq!(allocation.state.to_string(), "000000000100000000000000");
}

#[apply(descriptor)]
fn issue_cfa(wallet_desc: DescriptorType) {
    println!("wallet_desc {wallet_desc:?}");

    initialize();

    let mut wallet = BpTestWallet::with_descriptor(&wallet_desc);

    let issued_supply = 999;
    let name = "asset name";
    let precision = 2;
    let details = Some("some details");
    let terms_text = "Ricardian contract";
    let terms_media_fpath = Some(MEDIA_FPATH);
    let asset_info = AssetInfo::cfa(
        name,
        precision,
        details,
        terms_text,
        terms_media_fpath,
        vec![issued_supply],
    );
    let contract_id = wallet.issue_with_info(asset_info, vec![], None, None);

    let contract = wallet.contract_wrapper::<CollectibleFungibleAsset>(contract_id);
    assert_eq!(contract.name().to_string(), name.to_string());
    assert_eq!(
        contract.details().map(|d| d.to_string()),
        details.map(|d| d.to_string())
    );
    assert_eq!(contract.precision().decimals(), precision);
    let terms = contract.contract_terms();
    assert_eq!(terms.text.to_string(), terms_text.to_string());
    let terms_media = terms.media.unwrap();
    assert_eq!(terms_media.ty.to_string(), "image/jpeg");
    assert_eq!(
        terms_media.digest.to_string(),
        "02d2cc5d7883885bb7472e4fe96a07344b1d7cf794cb06943e1cdb5c57754d8a"
    );
    assert_eq!(contract.total_issued_supply().value(), issued_supply);

    let allocations = wallet.contract_fungible_allocations(contract_id, false);
    assert_eq!(allocations.len(), 1);
    let allocation = allocations[0];
    assert_eq!(allocation.state, Amount::from(issued_supply));
}

#[apply(descriptor)]
fn issue_ifa(wallet_desc: DescriptorType) {
    println!("wallet_desc {wallet_desc:?}");

    initialize();

    let mut wallet = BpTestWallet::with_descriptor(&wallet_desc);

    let issued_supply = 999;
    let ticker = "₮CKR";
    let name = "asset name";
    let precision = 2;
    let details = Some("some details");
    let terms_text = "Ricardian contract";
    let terms_media_fpath = Some(MEDIA_FPATH);
    let reject_list_url = Some(REJECT_LIST_URL);
    let inflation_info = vec![(wallet.get_utxo(None), 7), (wallet.get_utxo(None), 9)];
    let inflation_supply: u64 = inflation_info.iter().map(|(_, amt)| amt).sum();
    let asset_info = AssetInfo::ifa(
        Some(ticker),
        name,
        precision,
        details,
        terms_text,
        terms_media_fpath,
        reject_list_url,
        vec![issued_supply],
        inflation_info.clone(),
        (None, None),
    );
    let contract_id = wallet.issue_with_info(asset_info, vec![], None, None);

    let contract = wallet.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    assert_eq!(contract.ticker().unwrap().to_string(), ticker);
    assert_eq!(contract.name().to_string(), name);
    assert_eq!(contract.precision().decimals(), precision);
    assert_eq!(
        contract.details().map(|d| d.to_string()).as_deref(),
        details
    );
    let terms = contract.contract_terms();
    assert_eq!(terms.text.to_string(), terms_text.to_string());
    let terms_media = terms.media.unwrap();
    assert_eq!(terms_media.ty.to_string(), "image/jpeg");
    assert_eq!(
        terms_media.digest.to_string(),
        "02d2cc5d7883885bb7472e4fe96a07344b1d7cf794cb06943e1cdb5c57754d8a"
    );
    assert_eq!(
        contract.reject_list_url().map(|d| d.to_string()),
        reject_list_url.map(|d| d.to_string())
    );
    assert_eq!(contract.total_issued_supply().value(), issued_supply);
    assert_eq!(
        contract.max_supply().value(),
        issued_supply + inflation_supply
    );
    let inflation_allocations = contract
        .inflation_allocations(FilterIncludeAll)
        .map(|res| res.unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        inflation_allocations
            .iter()
            .map(|i| i.seal.outpoint().unwrap())
            .collect::<BTreeSet<_>>(),
        inflation_info
            .into_iter()
            .map(|(o, _)| o)
            .collect::<BTreeSet<_>>(),
    );
    let allocations = wallet.contract_fungible_allocations(contract_id, false);
    assert_eq!(allocations.len(), 1);
    let allocation = allocations[0];
    assert_eq!(allocation.state, Amount::from(issued_supply));
}

#[rstest]
#[case(None)]
#[case(Some(RejectListLocation::Url(RejectListUrl::try_from(REJECT_LIST_URL.to_owned()).unwrap())))]
#[case(Some(RejectListLocation::Evm(EvmContract {
    chain_id: BFA_CHAIN_ID,
    address: EvmAddress::from_str("0xdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef").unwrap(),
})))]
fn issue_bfa(#[case] reject_list: Option<RejectListLocation>) {
    initialize();

    let mut wallet = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let bridge_location = BridgeLocation::Evm(EvmContract {
        chain_id: BFA_CHAIN_ID,
        address: EvmAddress::default(),
    });
    // 16 characters, the maximum: 8 of them take 4 bytes in UTF-8
    let ticker = "₿FAティッカー🦀🦀🦀🦀🦀🦀🦀🦀";
    let name = "BFA asset name";
    let precision = 2;
    let details = Some("BFA details");
    let asset_info = AssetInfo::bfa(
        Some(ticker),
        name,
        precision,
        details,
        "BFA terms",
        None,
        bridge_location.clone(),
        reject_list.clone(),
        vec![wallet.get_utxo(None)],
    );
    let contract_id = wallet.issue_with_info(asset_info, vec![], None, None);

    let contract = wallet.contract_wrapper::<BridgedFungibleAsset>(contract_id);
    assert_eq!(contract.ticker().unwrap().to_string(), ticker);
    assert_eq!(contract.name().to_string(), name);
    assert_eq!(contract.precision().decimals(), precision);
    assert_eq!(
        contract.details().map(|d| d.to_string()).as_deref(),
        details
    );
    assert_eq!(contract.bridge_location(), bridge_location);
    assert_eq!(contract.reject_list(), reject_list);
}

#[rstest]
#[case(AS::Pfa)]
#[case(AS::Ifa)]
#[case(AS::Bfa)]
fn issue_without_ticker(#[case] asset_schema: AssetSchema) {
    println!("asset_schema {asset_schema:?}");

    initialize();

    let mut wallet = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let name = "asset name";
    let precision = 2;
    let asset_info = match asset_schema {
        AS::Pfa => AssetInfo::pfa(
            None,
            name,
            precision,
            None,
            "PFA terms",
            None,
            vec![999],
            CompressedPublicKey::from_str(
                "03b2dbebaf199c3e49bb18d2690f3d6777e566d6b075dce432c8f4f5cf2ffd3d8d",
            )
            .unwrap(),
        ),
        AS::Ifa => AssetInfo::ifa(
            None,
            name,
            precision,
            None,
            "IFA terms",
            None,
            None,
            vec![999],
            vec![],
            (None, None),
        ),
        AS::Bfa => AssetInfo::bfa(
            None,
            name,
            precision,
            None,
            "BFA terms",
            None,
            BridgeLocation::Evm(EvmContract {
                chain_id: BFA_CHAIN_ID,
                address: EvmAddress::default(),
            }),
            None,
            vec![wallet.get_utxo(None)],
        ),
        _ => unreachable!(),
    };
    let contract_id = wallet.issue_with_info(asset_info, vec![], None, None);

    let (ticker, contract_name, contract_precision) = match asset_schema {
        AS::Pfa => {
            let contract = wallet.contract_wrapper::<PermissionedFungibleAsset>(contract_id);
            (contract.ticker(), contract.name(), contract.precision())
        }
        AS::Ifa => {
            let contract = wallet.contract_wrapper::<InflatableFungibleAsset>(contract_id);
            (contract.ticker(), contract.name(), contract.precision())
        }
        AS::Bfa => {
            let contract = wallet.contract_wrapper::<BridgedFungibleAsset>(contract_id);
            (contract.ticker(), contract.name(), contract.precision())
        }
        _ => unreachable!(),
    };
    assert_eq!(ticker, None);
    assert_eq!(contract_name.to_string(), name);
    assert_eq!(contract_precision.decimals(), precision);
}

#[apply(descriptor)]
fn issue_nia_multiple_utxos(wallet_desc: DescriptorType) {
    println!("wallet_desc {wallet_desc:?}");

    initialize();

    let mut wallet = BpTestWallet::with_descriptor(&wallet_desc);

    let amounts = vec![222, 444, 333];
    let outpoints: Vec<_> = (0..amounts.len())
        .map(|_| Some(wallet.get_utxo(None)))
        .collect();
    let asset_info = AssetInfo::default_nia(amounts.clone());
    let contract_id = wallet.issue_with_info(asset_info, outpoints.clone(), None, None);

    let contract = wallet.contract_wrapper::<NonInflatableAsset>(contract_id);
    assert_eq!(
        contract.total_issued_supply().value(),
        amounts.iter().sum::<u64>()
    );

    let allocations = wallet.contract_fungible_allocations(contract_id, false);
    assert_eq!(allocations.len(), amounts.len());
    for (amt, outpoint) in amounts.iter().zip(outpoints.into_iter()) {
        let outpoint = outpoint.unwrap();
        assert!(allocations.iter().any(|a| a.state == Amount::from(*amt)
            && a.seal
                == ExplicitSeal {
                    txid: outpoint.txid,
                    vout: Vout::from_u32(outpoint.vout)
                }))
    }
}

#[apply(descriptor)]
fn issue_cfa_multiple_utxos(wallet_desc: DescriptorType) {
    println!("wallet_desc {wallet_desc:?}");

    initialize();

    let mut wallet = BpTestWallet::with_descriptor(&wallet_desc);

    let amounts = vec![222, 444, 333];
    let outpoints: Vec<_> = (0..amounts.len())
        .map(|_| Some(wallet.get_utxo(None)))
        .collect();
    let asset_info = AssetInfo::default_cfa(amounts.clone());
    let contract_id = wallet.issue_with_info(asset_info, outpoints.clone(), None, None);

    let contract = wallet.contract_wrapper::<CollectibleFungibleAsset>(contract_id);
    assert_eq!(
        contract.total_issued_supply().value(),
        amounts.iter().sum::<u64>()
    );

    let allocations = wallet.contract_fungible_allocations(contract_id, false);
    assert_eq!(allocations.len(), amounts.len());
    for (amt, outpoint) in amounts.iter().zip(outpoints.into_iter()) {
        let outpoint = outpoint.unwrap();
        assert!(allocations.iter().any(|a| a.state == Amount::from(*amt)
            && a.seal
                == ExplicitSeal {
                    txid: outpoint.txid,
                    vout: Vout::from_u32(outpoint.vout)
                }))
    }
}

#[rstest]
#[should_panic(expected = "InvoiceBeneficiaryWrongChainNet(BitcoinRegtest, LiquidTestnet)")]
#[case("standard_invoice")]
#[should_panic(expected = "NetworkMismatch")]
#[case("liquid_testnet_invoice")]
#[should_panic(expected = "ContractChainNetMismatch(BitcoinMainnet)")]
#[case("liquid_mainnet_invoice")]
fn issue_on_different_layers(#[case] scenario: &str) {
    initialize();

    let mut wlt_1 = if scenario == "liquid_mainnet_invoice" {
        let mut wlt = BpTestWallet::new_mainnet();
        // paying needs the mainnet UTXO holding the allocation
        wlt.sync();
        wlt
    } else {
        BpTestWallet::with_descriptor(&DescriptorType::Wpkh)
    };

    let issued_amt = 100;
    let amounts = vec![issued_amt];
    let asset_info = AssetInfo::default_nia(amounts.clone());
    let contract_chainnet = if scenario == "liquid_mainnet_invoice" {
        ChainNet::LiquidMainnet
    } else {
        ChainNet::LiquidTestnet
    };
    let mut builder = ContractBuilder::with(
        Identity::default(),
        asset_info.schema_rules(),
        contract_chainnet,
    );

    builder = asset_info.add_global_state(builder);

    let outpoint = if scenario == "liquid_mainnet_invoice" {
        Outpoint::from_str("bebcfcb200a17763f6932a6d6fca9448a4b46c5b737cc3810769a7403ef79ce6:0")
            .unwrap()
    } else {
        wlt_1.get_utxo(None)
    };

    builder = builder
        .add_fungible_state("assetOwner", get_builder_seal(outpoint, None), amounts[0])
        .unwrap();

    let contract = builder.issue_contract().expect("failure issuing contract");
    let resolver = wlt_1.get_resolver();
    wlt_1.import_contract(&contract, resolver);

    let mut wlt_2 = if scenario == "liquid_mainnet_invoice" {
        BpTestWallet::new_mainnet()
    } else {
        BpTestWallet::with_descriptor(&DescriptorType::Wpkh)
    };
    let contract_id = contract.contract_id();
    let amt = 60;
    let sats = 1000;

    match scenario {
        "standard_invoice" => {
            wlt_1.send(
                &mut wlt_2,
                TransferType::Witness,
                contract_id,
                amt,
                sats,
                None,
            );
        }
        "liquid_testnet_invoice" => {
            let address = wlt_2.get_address();
            let address_payload =
                address_payload_bitcoin_from_script_pubkey(&address.payload.script_pubkey());
            let beneficiary = Beneficiary::WitnessVout(Pay2Vout::new(address_payload), None);
            let builder = RgbInvoiceBuilder::new(XChainNet::LiquidTestnet(beneficiary))
                .set_contract(contract_id)
                .set_amount_raw(amt);
            let invoice = builder.finish();
            wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(sats), None, None);
        }
        "liquid_mainnet_invoice" => {
            let address = wlt_2.get_address();
            let address_payload =
                address_payload_bitcoin_from_script_pubkey(&address.payload.script_pubkey());
            let beneficiary = Beneficiary::WitnessVout(Pay2Vout::new(address_payload), None);
            let builder = RgbInvoiceBuilder::new(XChainNet::LiquidMainnet(beneficiary))
                .set_contract(contract_id)
                .set_amount_raw(issued_amt);
            let invoice = builder.finish();
            let (_, _, consignment) = wlt_1.pay_invoice(invoice, Some(500), Some(100));
            // the mainnet wallet rejects the Liquid contract before resolving anything, so neither
            // a sync nor a resolver is needed
            wlt_2.accept_transfer_unsynced(consignment, None, &NoResolver);
        }
        _ => unreachable!(),
    }
}

#[rstest]
#[case(AS::Nia)]
#[case(AS::Cfa)]
#[case(AS::Uda)]
#[case(AS::Pfa)]
#[case(AS::Ifa)]
fn deterministic_contract_id(#[case] asset_schema: AssetSchema) {
    println!("asset_schema {asset_schema:?}");

    initialize();

    let created_at = Some(1713261744);
    let outpoints = vec![Some(
        Outpoint::from_str("8d54c98d4c29a1ec4fd90635f543f0f7a871a78eb6a6e706342f831d92e3ba19:0")
            .unwrap(),
    )];
    let blinding = Some(654321);

    let (asset_info, expected_cid) = match asset_schema {
        AssetSchema::Nia => (
            AssetInfo::default_nia(vec![999]),
            "rgb:yZ4vYrcp-U0TGOKE-8OI9pIx-KI7kvYn-E~eZ6x7-HQedWw0",
        ),
        AssetSchema::Cfa => (
            AssetInfo::default_cfa(vec![999]),
            "rgb:Nkm0naXJ-TLQjJbZ-z1PbBWm-N9ZSlrM-NHPsyM8-KUB~Pog",
        ),
        AssetSchema::Uda => (
            AssetInfo::default_uda(),
            "rgb:AYzddSFf-K_6Piay-l_nnowW-YMDgUlJ-LniVRJP-C3b7uNQ",
        ),
        AssetSchema::Pfa => {
            let pubkey = CompressedPublicKey::from_str(
                "03b2dbebaf199c3e49bb18d2690f3d6777e566d6b075dce432c8f4f5cf2ffd3d8d",
            )
            .unwrap();
            (
                AssetInfo::default_pfa(vec![999], pubkey),
                "rgb:aZOg6etB-TeXxAZ_-DzuxKwk-QE9zqhO-gN2v8nC-adBghQ0",
            )
        }
        AssetSchema::Ifa => (
            AssetInfo::default_ifa(vec![999], vec![]),
            "rgb:XfN~0v3n-9W2m2B_-pgcF6Ic-38gLM~l-6Jpc24r-BdN~_hQ",
        ),
        AssetSchema::Bfa => unreachable!("BFA requires mint, not tested here"),
    };

    let mut wallet = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let contract_id = wallet.issue_with_info(asset_info, outpoints, created_at, blinding);

    assert_eq!(contract_id.to_string(), expected_cid.to_string());
}

#[test]
#[ignore = "Broken until we implement a depth-based ordering for globals"]
fn contract_globals_order() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issue_amounts = vec![999, 888, 777, 666, 555, 444, 333, 222, 111];
    let tot_inflation = issue_amounts[1..].iter().sum();
    dbg!(tot_inflation);
    let issuance_utxo = wlt_1.get_utxo(None);
    let contract_id = wlt_1.issue_ifa(issue_amounts[0], None, vec![(issuance_utxo, tot_inflation)]);

    for (i, inflation_amt) in issue_amounts[1..].iter().enumerate() {
        let contract = wlt_1.contract_wrapper::<InflatableFungibleAsset>(contract_id);
        let inflation_allocations = contract
            .inflation_allocations(AllocationFilter::Wallet.filter_for(&wlt_1))
            .map(|res| res.unwrap())
            .collect::<Vec<_>>();
        let inflation_outpoints = inflation_allocations
            .iter()
            .map(|oa| oa.seal.outpoint().unwrap())
            .collect::<Vec<_>>();
        wlt_1.inflate_ifa(contract_id, inflation_outpoints, vec![*inflation_amt]);
        wlt_1.update_witnesses(0, vec![]);
        let amts = IfaWrapper::with(wlt_1.contract_data(contract_id))
            .issuance_amounts()
            .iter()
            .map(|a| a.value())
            .collect::<Vec<_>>();
        let expected_amts = issue_amounts
            .clone()
            .into_iter()
            .take(i + 2)
            .rev()
            .collect::<Vec<_>>();
        assert_eq!(amts, expected_amts);
    }
    let amounts_len = issue_amounts.len();
    let contract_data = wlt_1.contract_data(contract_id);
    let global_details = contract_data
        .rules
        .schema()
        .global_types
        .get(&GS_ISSUED_SUPPLY)
        .unwrap();
    // nth consumes the iterator
    let mut issuance_global_iter = contract_data.state.global_all(GS_ISSUED_SUPPLY).unwrap();
    let mut idx = 0;
    for depth in [0, 3, 2, 0] {
        let entry = issuance_global_iter.nth(depth).unwrap().borrow().clone();
        let strict_val = contract_data
            .rules
            .types()
            .strict_deserialize_type(
                global_details.global_state_schema.sem_id,
                entry.data().as_slice(),
            )
            .unwrap()
            .unbox();
        idx += depth;
        assert_eq!(
            Amount::from_strict_val_unchecked(&strict_val).value(),
            issue_amounts[amounts_len - 1 - idx]
        );
        idx += 1;
    }
    assert!(issuance_global_iter.next().is_none());
    // at_depth doesn't consume the iterator
    let issuance_global_iter = contract_data.state.global_all(GS_ISSUED_SUPPLY).unwrap();
    for depth in [0, 0, 1, 2, 4, 3, 1, amounts_len - 1, 5] {
        let entry = issuance_global_iter
            .at_depth(depth)
            .unwrap()
            .borrow()
            .clone();
        let strict_val = contract_data
            .rules
            .types()
            .strict_deserialize_type(
                global_details.global_state_schema.sem_id,
                entry.data().as_slice(),
            )
            .unwrap()
            .unbox();
        assert_eq!(
            Amount::from_strict_val_unchecked(&strict_val).value(),
            issue_amounts[amounts_len - 1 - depth]
        );
    }
    assert!(issuance_global_iter.at_depth(amounts_len).is_none());
}
