pub mod utils;

use utils::*;

#[rstest]
// blinded
#[case(TT::Blinded, DT::Wpkh, DT::Wpkh, AS::Nia, AS::Nia)]
#[case(TT::Blinded, DT::Wpkh, DT::Tr, AS::Nia, AS::Cfa)]
#[case(TT::Blinded, DT::Tr, DT::Wpkh, AS::Nia, AS::Uda)]
#[case(TT::Blinded, DT::Tr, DT::Tr, AS::Cfa, AS::Cfa)]
#[case(TT::Blinded, DT::Wpkh, DT::Wpkh, AS::Cfa, AS::Nia)]
#[case(TT::Blinded, DT::Wpkh, DT::Tr, AS::Cfa, AS::Uda)]
#[case(TT::Blinded, DT::Tr, DT::Wpkh, AS::Uda, AS::Uda)]
#[case(TT::Blinded, DT::Tr, DT::Tr, AS::Uda, AS::Nia)]
#[case(TT::Blinded, DT::Wpkh, DT::Tr, AS::Uda, AS::Cfa)]
// witness
#[case(TT::Witness, DT::Tr, DT::Wpkh, AS::Nia, AS::Nia)]
#[case(TT::Witness, DT::Tr, DT::Tr, AS::Nia, AS::Cfa)]
#[case(TT::Witness, DT::Wpkh, DT::Wpkh, AS::Nia, AS::Uda)]
#[case(TT::Witness, DT::Wpkh, DT::Tr, AS::Cfa, AS::Cfa)]
#[case(TT::Witness, DT::Tr, DT::Wpkh, AS::Cfa, AS::Nia)]
#[case(TT::Witness, DT::Tr, DT::Tr, AS::Cfa, AS::Uda)]
#[case(TT::Witness, DT::Wpkh, DT::Wpkh, AS::Uda, AS::Uda)]
#[case(TT::Witness, DT::Wpkh, DT::Tr, AS::Uda, AS::Nia)]
#[case(TT::Witness, DT::Tr, DT::Wpkh, AS::Uda, AS::Cfa)]
fn transfer_loop(
    #[case] transfer_type: TransferType,
    #[case] wlt_1_desc: DescriptorType,
    #[case] wlt_2_desc: DescriptorType,
    #[case] asset_schema_1: AssetSchema,
    #[case] asset_schema_2: AssetSchema,
) {
    println!(
        "transfer_type {transfer_type:?} wlt_1_desc {wlt_1_desc:?} wlt_2_desc {wlt_2_desc:?} \
        asset_schema_1 {asset_schema_1:?} asset_schema_2 {asset_schema_2:?}"
    );

    initialize();

    match (wlt_1_desc, wlt_2_desc) {
        (DescriptorType::Wpkh, DescriptorType::Wpkh) => {
            let wlt_1 = BdkTestWallet::with_descriptor(&wlt_1_desc);
            let wlt_2 = BdkTestWallet::with_descriptor(&wlt_2_desc);
            transfer_loop_impl(wlt_1, wlt_2, transfer_type, asset_schema_1, asset_schema_2);
        }
        (DescriptorType::Wpkh, DescriptorType::Tr) => {
            let wlt_1 = BdkTestWallet::with_descriptor(&wlt_1_desc);
            let wlt_2 = BpTestWallet::with_descriptor(&wlt_2_desc);
            transfer_loop_impl(wlt_1, wlt_2, transfer_type, asset_schema_1, asset_schema_2);
        }
        (DescriptorType::Tr, DescriptorType::Wpkh) => {
            let wlt_1 = BpTestWallet::with_descriptor(&wlt_1_desc);
            let wlt_2 = BdkTestWallet::with_descriptor(&wlt_2_desc);
            transfer_loop_impl(wlt_1, wlt_2, transfer_type, asset_schema_1, asset_schema_2);
        }
        (DescriptorType::Tr, DescriptorType::Tr) => {
            let wlt_1 = BpTestWallet::with_descriptor(&wlt_1_desc);
            let wlt_2 = BpTestWallet::with_descriptor(&wlt_2_desc);
            transfer_loop_impl(wlt_1, wlt_2, transfer_type, asset_schema_1, asset_schema_2);
        }
    }
}

fn transfer_loop_impl<W1, D1, W2, D2>(
    mut wlt_1: TestWallet<W1, D1>,
    mut wlt_2: TestWallet<W2, D2>,
    transfer_type: TransferType,
    asset_schema_1: AssetSchema,
    asset_schema_2: AssetSchema,
) where
    W1: WalletProvider,
    W2: WalletProvider,
    TestWallet<W1, D1>: TestWalletExt,
    <TestWallet<W1, D1> as TestWalletExt>::Psbt: Serialize,
    TestWallet<W2, D2>: TestWalletExt,
    <TestWallet<W2, D2> as TestWalletExt>::Psbt: Serialize,
{
    let issued_supply_1 = 999;
    let issued_supply_2 = 666;

    let mut sats = 9000;

    // wlt_1 issues 2 assets on the same UTXO
    let utxo = wlt_1.get_utxo(None);
    let contract_id_1 = match asset_schema_1 {
        AssetSchema::Nia => wlt_1.issue_nia(issued_supply_1, Some(&utxo)),
        AssetSchema::Uda => wlt_1.issue_uda(Some(&utxo)),
        AssetSchema::Cfa => wlt_1.issue_cfa(issued_supply_1, Some(&utxo)),
        _ => unreachable!(),
    };
    let contract_id_2 = match asset_schema_2 {
        AssetSchema::Nia => wlt_1.issue_nia(issued_supply_2, Some(&utxo)),
        AssetSchema::Uda => wlt_1.issue_uda(Some(&utxo)),
        AssetSchema::Cfa => wlt_1.issue_cfa(issued_supply_2, Some(&utxo)),
        _ => unreachable!(),
    };
    wlt_1.check_allocations(contract_id_1, asset_schema_1, vec![issued_supply_1], true);
    wlt_1.check_allocations(contract_id_2, asset_schema_2, vec![issued_supply_2], true);

    // wlt_1 spends asset 1, automatically moving the others
    let amount_1 = if asset_schema_1 == AssetSchema::Uda {
        1
    } else {
        99
    };
    wlt_1.send(
        &mut wlt_2,
        transfer_type,
        contract_id_1,
        amount_1,
        sats,
        None,
    );
    wlt_1.check_allocations(
        contract_id_1,
        asset_schema_1,
        vec![issued_supply_1 - amount_1],
        false,
    );
    wlt_1.check_allocations(contract_id_2, asset_schema_2, vec![issued_supply_2], true);
    wlt_2.check_allocations(contract_id_1, asset_schema_1, vec![amount_1], true);

    // wlt_1 spends asset 1 change (only if possible)
    let amount_2 = 33;
    if asset_schema_1 != AssetSchema::Uda {
        wlt_1.send(
            &mut wlt_2,
            transfer_type,
            contract_id_1,
            amount_2,
            sats,
            None,
        );
        wlt_1.check_allocations(
            contract_id_1,
            asset_schema_1,
            vec![issued_supply_1 - amount_1 - amount_2],
            false,
        );
        wlt_1.check_allocations(contract_id_2, asset_schema_2, vec![issued_supply_2], true);
        wlt_2.check_allocations(
            contract_id_1,
            asset_schema_1,
            vec![amount_1, amount_2],
            true,
        );
    }

    // wlt_1 spends asset 2
    let amount_3 = if asset_schema_2 == AssetSchema::Uda {
        1
    } else {
        22
    };
    wlt_1.send(
        &mut wlt_2,
        transfer_type,
        contract_id_2,
        amount_3,
        sats,
        None,
    );
    wlt_1.check_allocations(
        contract_id_1,
        asset_schema_1,
        vec![issued_supply_1 - amount_1 - amount_2],
        false,
    );
    wlt_1.check_allocations(
        contract_id_2,
        asset_schema_2,
        vec![issued_supply_2 - amount_3],
        false,
    );
    wlt_2.check_allocations(
        contract_id_1,
        asset_schema_1,
        vec![amount_1, amount_2],
        true,
    );
    wlt_2.check_allocations(contract_id_2, asset_schema_2, vec![amount_3], true);

    // wlt_2 spends received allocation(s) of asset 1
    let amount_4 = if asset_schema_1 == AssetSchema::Uda {
        1
    } else {
        111
    };
    sats -= 1000;
    wlt_2.send(
        &mut wlt_1,
        transfer_type,
        contract_id_1,
        amount_4,
        sats,
        None,
    );
    wlt_1.check_allocations(
        contract_id_1,
        asset_schema_1,
        vec![issued_supply_1 - amount_1 - amount_2, amount_4],
        true,
    );
    wlt_1.check_allocations(
        contract_id_2,
        asset_schema_2,
        vec![issued_supply_2 - amount_3],
        false,
    );
    wlt_2.check_allocations(
        contract_id_1,
        asset_schema_1,
        vec![amount_1 + amount_2 - amount_4],
        false,
    );
    wlt_2.check_allocations(contract_id_2, asset_schema_2, vec![amount_3], true);

    // wlt_2 spends asset 2
    let amount_5 = if asset_schema_2 == AssetSchema::Uda {
        1
    } else {
        11
    };
    sats -= 1000;
    wlt_2.send(
        &mut wlt_1,
        transfer_type,
        contract_id_2,
        amount_5,
        sats,
        None,
    );
    wlt_1.check_allocations(
        contract_id_1,
        asset_schema_1,
        vec![issued_supply_1 - amount_1 - amount_2, amount_4],
        true,
    );
    wlt_1.check_allocations(
        contract_id_2,
        asset_schema_2,
        vec![issued_supply_2 - amount_3, amount_5],
        true,
    );
    wlt_2.check_allocations(
        contract_id_1,
        asset_schema_1,
        vec![amount_1 + amount_2 - amount_4],
        false,
    );
    wlt_2.check_allocations(
        contract_id_2,
        asset_schema_2,
        vec![amount_3 - amount_5],
        false,
    );

    // wlt_1 spends asset 1, received back
    let amount_6 = if asset_schema_1 == AssetSchema::Uda {
        1
    } else {
        issued_supply_1 - amount_1 - amount_2 + amount_4
    };
    sats -= 1000;
    wlt_1.send(
        &mut wlt_2,
        transfer_type,
        contract_id_1,
        amount_6,
        sats,
        None,
    );
    wlt_1.check_allocations(contract_id_1, asset_schema_1, vec![], false);
    wlt_1.check_allocations(
        contract_id_2,
        asset_schema_2,
        vec![issued_supply_2 - amount_3, amount_5],
        true,
    );
    wlt_2.check_allocations(
        contract_id_1,
        asset_schema_1,
        vec![amount_1 + amount_2 - amount_4, amount_6],
        true,
    );
    wlt_2.check_allocations(
        contract_id_2,
        asset_schema_2,
        vec![amount_3 - amount_5],
        false,
    );

    // wlt_1 spends asset 2, received back
    let amount_7 = if asset_schema_2 == AssetSchema::Uda {
        1
    } else {
        issued_supply_2 - amount_3 + amount_5
    };
    sats -= 1000;
    wlt_1.send(
        &mut wlt_2,
        transfer_type,
        contract_id_2,
        amount_7,
        sats,
        None,
    );
    wlt_1.check_allocations(contract_id_1, asset_schema_1, vec![], false);
    wlt_1.check_allocations(contract_id_2, asset_schema_2, vec![], false);
    wlt_2.check_allocations(
        contract_id_1,
        asset_schema_1,
        vec![amount_1 + amount_2 - amount_4, amount_6],
        true,
    );
    wlt_2.check_allocations(
        contract_id_2,
        asset_schema_2,
        vec![amount_3 - amount_5, amount_7],
        true,
    );
}

#[rstest]
#[case(AS::Nia)]
#[case(AS::Cfa)]
#[case(AS::Uda)]
#[case(AS::Pfa)]
#[case(AS::Ifa)]
fn unknown_schema_definition(#[case] asset_schema: AssetSchema) {
    println!("asset_schema {asset_schema:?}");

    initialize();

    // the issuer knows the schema definition, the receiver does not
    let mut wlt_1 = BpTestWallet::with(&DescriptorType::Wpkh, None, true);
    let mut wlt_2 = BpTestWallet::with(&DescriptorType::Wpkh, None, false);

    let (contract_id, secret_key) = match asset_schema {
        AssetSchema::Bfa => unreachable!("BFA requires mint, not tested here"),
        AssetSchema::Nia => (wlt_1.issue_nia(600, None), None),
        AssetSchema::Uda => (wlt_1.issue_uda(None), None),
        AssetSchema::Cfa => (wlt_1.issue_cfa(600, None), None),
        AssetSchema::Pfa => {
            let (secret_key, public_key) = generate_keypair(&mut rand::rng());
            let pubkey = CompressedPublicKey::from_slice(&public_key.serialize()).unwrap();
            (wlt_1.issue_pfa(600, None, pubkey), Some(secret_key))
        }
        AssetSchema::Ifa => (wlt_1.issue_ifa(600, None, vec![]), None),
    };

    let invoice = wlt_2.invoice(
        contract_id,
        asset_schema.schema().schema_id(),
        1,
        InvoiceType::Blinded(None),
    );
    let (mut consignment, tx, _, _) = wlt_1.pay_full(invoice, Some(2000), None, true, None);
    if let Some(secret_key) = secret_key {
        // permissioned assets require the issuer's signature on each transition
        consignment.modify_bundle(txid_bp_to_bitcoin(tx.txid()), |witness_bundle| {
            for KnownTransition { opid, transition } in
                witness_bundle.bundle_mut().known_transitions.iter_mut()
            {
                let msg = Message::from_digest(opid.as_ref().into_inner());
                let signature = secret_key.sign_ecdsa(msg);
                transition.signature =
                    Some(Bytes64::from_array(signature.serialize_compact()).into());
            }
        });
    }

    // a consignment carries only its schema id, so it still validates against
    // the schema supplied out-of-band...
    let schema_rules = asset_schema.schema_rules();
    let validated = consignment
        .clone()
        .validate(
            &schema_rules,
            &wlt_2.get_resolver(),
            &ValidationConfig {
                chain_net: wlt_2.chain_net(),
                ..Default::default()
            },
        )
        .unwrap();

    // ...but it cannot be accepted, since the receiver's store has no schema
    let resolver = wlt_2.get_resolver();
    let res = wlt_2
        .stock_mut()
        .accept_transfer(validated.clone(), &resolver)
        .unwrap_err();
    assert!(
        matches!(
            res,
            StockError::SchemaNotImported(id) if id == asset_schema.schema().schema_id()
        ),
        "unexpected error: {res:?}"
    );

    // after importing the schema definition the same consignment is accepted
    wlt_2.import_schema_definition(asset_schema);
    wlt_2
        .stock_mut()
        .accept_transfer(validated, &resolver)
        .unwrap();
}

#[rstest]
#[case(false, false)]
#[case(false, true)]
#[case(true, false)]
#[case(true, true)]
fn rbf_transfer(#[case] same_bundle: bool, #[case] mine_original: bool) {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issue_supply = 600;
    let utxo = wlt_1.get_utxo(Some(10_000));
    let asset_info = AssetInfo::default_nia(vec![issue_supply]);
    let contract_id = wlt_1.issue_with_info(asset_info, vec![Some(utxo)], None, None);
    let schema_id = wlt_1.schema_id(contract_id);
    let amount = 400;

    // paying the invoice again blinds the witness seals anew, so the replacement carries a new
    // bundle; coloring a PSBT with static blinding and nonce keeps the transition identical, so
    // the fee bump only changes the witness: one bundle anchored under two TXs
    let invoice = wlt_2.invoice(contract_id, schema_id, amount, InvoiceType::Witness);
    let witness_info_2 = wlt_2.get_witness_info(Some(2000), None);
    let witness_info_1 = wlt_1.get_witness_info(None, None);
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![utxo],
                assignments: vec![
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_2),
                        amount,
                    },
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_1),
                        amount: issue_supply - amount,
                    },
                ],
            },
        )]),
        static_blinding: Some(666),
        nonce: Some(u64::MAX),
        close_method: CloseMethod::OpretFirst,
    };

    stop_mining();
    let initial_height = get_height();
    let mut transfer = |fee: u64| -> (Tx, Transfer) {
        if same_bundle {
            let (mut consignments, tx, _, _) =
                wlt_1.pay_full_flexible(coloring_info.clone(), Some(fee), None);
            (tx, consignments.remove(&contract_id).unwrap())
        } else {
            let (consignment, tx, _, _) =
                wlt_1.pay_full(invoice.clone(), None, Some(fee), true, None);
            (tx, consignment)
        }
    };
    let (tx_original, consignment_original) = transfer(500);
    wlt_2.accept_transfer(consignment_original.clone(), None);

    // retry with higher fees, TX hasn't been mined
    assert_eq!(get_height(), initial_height);
    let (tx_replacement, consignment_replacement) = transfer(1000);
    wlt_2.accept_transfer(consignment_replacement.clone(), None);
    assert_eq!(get_height(), initial_height);

    let bundle_id = |consignment: &Transfer| consignment.bundles[0].bundle.bundle_id();
    assert_eq!(
        bundle_id(&consignment_original) == bundle_id(&consignment_replacement),
        same_bundle
    );
    let txid_original = txid_bp_to_bitcoin(tx_original.txid());
    let txid_replacement = txid_bp_to_bitcoin(tx_replacement.txid());
    assert_ne!(txid_original, txid_replacement);

    let txid_mined = if mine_original {
        // the replacement evicted the original from the mempool, but a miner still confirms the
        // original: the witness stored first is the one that ends up valid
        mine_txs(&[tx_original]);
        txid_original
    } else {
        wlt_1.mine_tx(&txid_replacement, true);
        txid_replacement
    };
    assert!(matches!(
        wlt_1.get_witness_ord(&txid_mined),
        WitnessOrd::Mined(_)
    ));
    wlt_1.sync_and_update_witnesses(None);
    wlt_2.sync_and_update_witnesses(None);

    wlt_1.check_allocations(contract_id, schema_id, vec![issue_supply - amount], false);
    wlt_2.check_allocations(contract_id, schema_id, vec![amount], false);

    wlt_2.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id,
        amount,
        1000,
        None,
    );
}

/// A bundle anchored under several TXs: the consignment requested for one of them must carry
/// that witness, whichever of them ranks first. Two same-bundle TXs are pending at once, the
/// second sorting after the first, and the receiver is handed the consignment for each in turn.
#[test]
fn consign_requested_witness() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issue_supply = 600;
    let utxo = wlt_1.get_utxo(Some(10_000));
    let asset_info = AssetInfo::default_nia(vec![issue_supply]);
    let contract_id = wlt_1.issue_with_info(asset_info, vec![Some(utxo)], None, None);
    let schema_id = wlt_1.schema_id(contract_id);
    let amount = 400;
    let witness_info_2 = wlt_2.get_witness_info(Some(2000), None);
    let witness_info_1 = wlt_1.get_witness_info(None, None);
    let beneficiaries = vec![
        witness_info_2.btc_beneficiary(),
        witness_info_1.btc_beneficiary(),
    ];
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![utxo],
                assignments: vec![
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_2),
                        amount,
                    },
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_1),
                        amount: issue_supply - amount,
                    },
                ],
            },
        )]),
        static_blinding: Some(666),
        nonce: Some(u64::MAX),
        close_method: CloseMethod::OpretFirst,
    };

    stop_mining();
    // a witness for the bundle whose txid sorts after `after`, so that it is not the one ranked
    // first among the bundle's witnesses, with the consignment requested for it
    let mut consign = |mut fee: u64, after: Option<Txid>| -> (Txid, Transfer) {
        loop {
            let (mut psbt, mut meta) =
                wlt_1.construct_psbt(vec![utxo], beneficiaries.clone(), Some(fee));
            let (fascia, asset_beneficiaries, _, _) =
                wlt_1.color_psbt(&mut psbt, &mut meta, coloring_info.clone(), None);
            let txid = txid_bp_to_bitcoin(psbt.txid());
            if after.is_some_and(|a| txid < a) {
                fee += 1;
                continue;
            }
            let tx = wlt_1.sign_finalize_extract(&mut psbt);
            wlt_1.broadcast_tx(&tx);
            wlt_1.consume_fascia(fascia, tx.txid());
            let vout = match asset_beneficiaries[&contract_id][0] {
                BuilderSeal::Revealed(seal) => seal.vout,
                BuilderSeal::Concealed(_) => unreachable!(),
            };
            let consignment = wlt_1.consign_transfer(
                contract_id,
                vec![ExplicitSeal::with(txid, vout)],
                vec![],
                [],
                Some(tx.txid()),
                None,
            );
            return (txid, consignment);
        }
    };
    let mut accept = |txid: Txid, consignment: Transfer| {
        assert_eq!(consignment.bundles[0].witness_id(), txid);
        wlt_2.accept_transfer(consignment, None);
    };
    let (txid_1, consignment_1) = consign(500, None);
    accept(txid_1, consignment_1);
    let (txid_2, consignment_2) = consign(1000, Some(txid_1));
    accept(txid_2, consignment_2);

    // the replacement confirms: the receiver holds the allocation at its outpoint
    wlt_1.mine_tx(&txid_2, true);
    wlt_2.sync_and_update_witnesses(None);
    wlt_2.check_allocations(contract_id, schema_id, vec![amount], false);
    assert!(
        wlt_2
            .contract_fungible_allocations(contract_id, false)
            .iter()
            .all(|fa| fa.seal.txid() == Some(txid_2))
    );
}

/// A bundle anchored under several TXs is listed under every witness that is not archived, on
/// both sides of the transfer: which of the TXs stands is not known until the witnesses are
/// told apart, and a filter on owned outpoints decides, not the listing. Once one witness is
/// archived only the other is listed.
#[test]
fn same_bundle_listed_per_witness() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issue_supply = 600;
    let utxo = wlt_1.get_utxo(Some(10_000));
    let asset_info = AssetInfo::default_nia(vec![issue_supply]);
    let contract_id = wlt_1.issue_with_info(asset_info, vec![Some(utxo)], None, None);
    let amount = 400;
    let change = issue_supply - amount;
    let witness_info_2 = wlt_2.get_witness_info(Some(2000), None);
    let witness_info_1 = wlt_1.get_witness_info(None, None);
    // the same transition both times: same seals through static blinding, same nonce
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![utxo],
                assignments: vec![
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_2),
                        amount,
                    },
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_1),
                        amount: change,
                    },
                ],
            },
        )]),
        static_blinding: Some(666),
        nonce: Some(u64::MAX),
        close_method: CloseMethod::OpretFirst,
    };

    // the transition allocations the stock lists, whichever outpoint they land on, as
    // (witness, seal txid, amount)
    let listed = |wlt: &BpTestWallet| {
        wlt.contract_data(contract_id)
            .fungible("assetOwner", AllocationFilter::Stock.filter_for(wlt))
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .into_iter()
            .filter_map(|fa| Some((fa.witness?, fa.seal.txid()?, fa.state.value())))
            .collect::<BTreeSet<_>>()
    };

    stop_mining();
    let [txid_1, txid_2] = [500, 1000].map(|fee| {
        let (consignments, tx, _, _) =
            wlt_1.pay_full_flexible(coloring_info.clone(), Some(fee), None);
        for consignment in consignments.into_values() {
            wlt_2.accept_transfer(consignment, None);
        }
        txid_bp_to_bitcoin(tx.txid())
    });
    resume_mining();

    // the receiver holds the change too: a revealed seal in the last transition
    let expected = bset![
        (txid_1, txid_1, amount),
        (txid_1, txid_1, change),
        (txid_2, txid_2, amount),
        (txid_2, txid_2, change),
    ];
    assert_eq!(listed(&wlt_1), expected);
    assert_eq!(listed(&wlt_2), expected);

    // the first TX is replaced for good: nothing is listed under it any more
    for wlt in [&mut wlt_1, &mut wlt_2] {
        wlt.wallet
            .stock_mut()
            .upsert_witness(txid_1, WitnessOrd::Archived)
            .unwrap();
    }
    let expected = bset![(txid_2, txid_2, amount), (txid_2, txid_2, change)];
    assert_eq!(listed(&wlt_1), expected);
    assert_eq!(listed(&wlt_2), expected);
}

#[rstest]
#[case(TransferType::Blinded)]
#[case(TransferType::Witness)]
fn same_transfer_twice_update_witnesses(#[case] transfer_type: TransferType) {
    println!("transfer_type {transfer_type:?}");

    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issue_supply = 2000;
    let contract_id = wlt_1.issue_nia(issue_supply, None);
    let schema_id = wlt_1.schema_id(contract_id);

    let amount = 100;
    let invoice = wlt_2.invoice(contract_id, schema_id, amount, transfer_type);
    let _ = wlt_1.pay_full(invoice.clone(), None, Some(500), false, None);

    wlt_1.sync_and_update_witnesses(None);

    // with TransferType::Blinded this fails with an AbsentValidWitness error
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, Some(1000), true, None);

    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_2.accept_transfer(consignment, None);
    wlt_1.sync();

    wlt_1.check_allocations(contract_id, schema_id, vec![issue_supply - amount], false);
    wlt_2.check_allocations(contract_id, schema_id, vec![amount], false);

    wlt_2.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id,
        amount,
        1000,
        None,
    );
}

#[rstest]
#[case(TT::Blinded)]
#[case(TT::Witness)]
fn invoice_reuse(#[case] transfer_type: TransferType) {
    println!("transfer_type {transfer_type:?}");

    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let asset_info = AssetInfo::default_nia(vec![500, 400]);
    let contract_id = wlt_1.issue_with_info(asset_info, vec![None, None], None, None);
    let schema_id = wlt_1.schema_id(contract_id);

    let amount = 300;
    let invoice = wlt_2.invoice(contract_id, schema_id, amount, transfer_type);
    wlt_1.send_to_invoice(&mut wlt_2, invoice.clone(), Some(500), None, None);
    let (consignment, _) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(600), None, None);

    wlt_1.check_allocations(contract_id, schema_id, vec![200, 100], false);
    wlt_2.check_allocations(contract_id, schema_id, vec![amount, amount], false);

    // with TransferType::Blinded this fails: bundle for 1st transfer is also included
    assert_eq!(consignment.bundles.len(), 1);
}

#[test]
fn accept_0conf() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issue_supply = 600;
    let contract_id = wlt_1.issue_nia(issue_supply, None);
    let schema_id = wlt_1.schema_id(contract_id);

    let amt = 200;
    let invoice = wlt_2.invoice(contract_id, schema_id, amt, InvoiceType::Witness);
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice.clone(), None, None, true, None);
    let txid = txid_bp_to_bitcoin(tx.txid());

    wlt_2.accept_transfer(consignment.clone(), None);

    // wlt_2 sees the allocation even if TX has not been mined
    wlt_2.check_allocations(contract_id, schema_id, vec![amt], false);

    wlt_1.sync();

    let wlt_1_change_amt = issue_supply - amt;

    // wlt_1 needs to get tentative allocations to see its change from the unmined TX
    let allocations: Vec<FungibleAllocation> = wlt_1
        .contract_fungible_allocations(contract_id, true)
        .into_iter()
        .filter(|fa| fa.seal.txid() == Some(txid))
        .collect();
    assert_eq!(allocations.len(), 1);
    assert!(
        allocations
            .iter()
            .any(|fa| fa.state == Amount::from(wlt_1_change_amt))
    );

    // after mining, wlt_1 doesn't need to get tentative allocations to see the change
    mine(false);
    wlt_1.sync();
    wlt_1.check_allocations(contract_id, schema_id, vec![wlt_1_change_amt], false);
}

#[rstest]
#[case(false, false)]
#[case(true, false)]
#[case(false, true)]
fn ln_transfers(
    #[case] update_witnesses_before_htlc: bool,
    #[case] mine_first_same_bundle_witness: bool,
) {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let pre_funding_height = get_height();

    let utxo_1 = wlt_1.get_utxo(Some(10_000));
    let utxo_2 = wlt_1.get_utxo(Some(20_000));
    let amounts = vec![600, 300];
    let outpoints = vec![Some(utxo_1), Some(utxo_2)];
    let asset_info = AssetInfo::default_nia(amounts.clone());
    let contract_id = wlt_1.issue_with_info(asset_info, outpoints, None, None);

    struct LNFasciaResolver {}
    impl WitnessOrdProvider for LNFasciaResolver {
        fn witness_ord(&self, _: Txid) -> Result<WitnessOrd, WitnessResolverError> {
            Ok(WitnessOrd::Ignored)
        }
    }

    println!("\n1. fake commitment TX (no HTLCs)");
    let witness_info_0 = wlt_2.get_witness_info(Some(2000), None);
    let witness_info_1 = wlt_1.get_witness_info(None, None);
    let beneficiaries = vec![
        (witness_info_0.address(), witness_info_0.amount_sats),
        (witness_info_1.address(), witness_info_1.amount_sats),
    ];
    let (mut psbt, mut meta) = wlt_1.construct_psbt(vec![utxo_1], beneficiaries, None);
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![utxo_1],
                assignments: vec![
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_0.clone()),
                        amount: 100,
                    },
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_1.clone()),
                        amount: 500,
                    },
                ],
            },
        )]),
        static_blinding: Some(666),
        nonce: Some(u64::MAX - 1),
        close_method: CloseMethod::OpretFirst,
    };
    let (fascia, _asset_beneficiaries, _, _) =
        wlt_1.color_psbt(&mut psbt, &mut meta, coloring_info.clone(), None);
    wlt_1.consume_fascia_custom_resolver(fascia.clone(), LNFasciaResolver {});
    wlt_1.debug_logs(contract_id, AllocationFilter::WalletAll);
    let psbt_same_bundle_1 = psbt.clone();
    let txid_same_bundle_1 = psbt.txid();
    let witness_info_0_same_bundle = witness_info_0;
    let witness_info_1_same_bundle = witness_info_1;
    let coloring_info_same_bundle = coloring_info;

    let htlc_vout = 2;
    let htlc_rgb_amt = 200;
    let htlc_btc_amt = 4000;
    let htlc_witness_info = wlt_1.get_witness_info(Some(htlc_btc_amt), None);

    // no problem: since there's no htlc for this commitment
    wlt_1.sync_and_update_witnesses(Some(pre_funding_height));

    println!("\n2. fake commitment TX (1 HTLC)");
    let witness_info_0 = wlt_2.get_witness_info(Some(2000), None);
    let witness_info_1 = wlt_1.get_witness_info(None, None);
    let beneficiaries = vec![
        (witness_info_0.address(), witness_info_0.amount_sats),
        (witness_info_1.address(), witness_info_1.amount_sats),
        (htlc_witness_info.address(), htlc_witness_info.amount_sats),
    ];
    let (mut psbt, mut meta) = wlt_1.construct_psbt(vec![utxo_1], beneficiaries, None);
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![utxo_1],
                assignments: vec![
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_0),
                        amount: 100,
                    },
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_1),
                        amount: 300,
                    },
                    AssetAssignment {
                        destination: AssetDestination::Witness(htlc_witness_info.clone()),
                        amount: htlc_rgb_amt,
                    },
                ],
            },
        )]),
        static_blinding: Some(666),
        nonce: Some(u64::MAX - 1),
        close_method: CloseMethod::OpretFirst,
    };
    let (fascia, _asset_beneficiaries, _, _) =
        wlt_1.color_psbt(&mut psbt, &mut meta, coloring_info, None);
    wlt_1.consume_fascia_custom_resolver(fascia.clone(), LNFasciaResolver {});
    wlt_1.debug_logs(contract_id, AllocationFilter::WalletAll);

    if update_witnesses_before_htlc {
        wlt_1.sync_and_update_witnesses(Some(pre_funding_height));
    }

    println!("\n3. fake HTLC TX");
    let txid = fascia.witness_id();
    let input_outpoint = Outpoint::new(txid, htlc_vout);
    let witness_info_0 = wlt_1.get_witness_info(None, None);
    let beneficiaries = vec![(witness_info_0.address(), witness_info_0.amount_sats)];
    let (mut psbt, mut meta) = wlt_1.construct_psbt_offchain(
        vec![(
            outpoint_bitcoin_to_bp(input_outpoint),
            htlc_btc_amt,
            htlc_witness_info.terminal(),
            htlc_witness_info.script_pubkey(),
        )],
        beneficiaries,
        None,
    );
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![input_outpoint],
                assignments: vec![AssetAssignment {
                    destination: AssetDestination::Witness(witness_info_0),
                    amount: htlc_rgb_amt,
                }],
            },
        )]),
        static_blinding: Some(666),
        nonce: Some(u64::MAX),
        close_method: CloseMethod::OpretFirst,
    };
    let (fascia, _asset_beneficiaries, _, _) =
        wlt_1.color_psbt(&mut psbt, &mut meta, coloring_info, None);
    wlt_1.consume_fascia_custom_resolver(fascia.clone(), LNFasciaResolver {});
    wlt_1.debug_logs(contract_id, AllocationFilter::WalletAll);

    println!("\n4. fake commitment TX (no HTLCs)");
    let beneficiaries = vec![
        (witness_info_0_same_bundle.address(), Some(3001)),
        (witness_info_1_same_bundle.address(), None),
    ];
    let (mut psbt, mut meta) = wlt_1.construct_psbt(vec![utxo_1], beneficiaries, None);
    let coloring_info = coloring_info_same_bundle;
    let (mut fascia, _asset_beneficiaries, _, _) =
        wlt_1.color_psbt(&mut psbt, &mut meta, coloring_info, None);
    wlt_1.debug_logs(contract_id, AllocationFilter::WalletAll);
    let mut txid_same_bundle_2 = psbt.txid();
    let mut offset = 0;
    // this will make sure that in select_valid_witness the first TXID will be the one with
    // WitnessOrd::Ignored, when we want the one with WitnessOrd::Mined to be selected instead
    while (txid_same_bundle_1 > txid_same_bundle_2) != mine_first_same_bundle_witness {
        psbt.fallback_locktime = BpLockTime::from_height(offset);
        txid_same_bundle_2 = psbt.txid();
        offset += 1;
    }
    fascia.update_witness_tx(psbt.unsigned_tx());
    wlt_1.consume_fascia_custom_resolver(fascia.clone(), LNFasciaResolver {});
    let old_psbt = psbt.clone();

    println!("\n5. fake commitment TX (1 HTLC)");
    let htlc_rgb_amt = 180;
    let witness_info_0 = wlt_2.get_witness_info(Some(2000), None);
    let witness_info_1 = wlt_1.get_witness_info(None, None);
    let beneficiaries = vec![
        (witness_info_0.address(), witness_info_0.amount_sats),
        (witness_info_1.address(), witness_info_1.amount_sats),
        (htlc_witness_info.address(), htlc_witness_info.amount_sats),
    ];
    let (mut psbt, mut meta) = wlt_1.construct_psbt(vec![utxo_1], beneficiaries, None);
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![utxo_1],
                assignments: vec![
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_0),
                        amount: 122,
                    },
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_1),
                        amount: 298,
                    },
                    AssetAssignment {
                        destination: AssetDestination::Witness(htlc_witness_info.clone()),
                        amount: htlc_rgb_amt,
                    },
                ],
            },
        )]),
        static_blinding: Some(666),
        nonce: Some(u64::MAX - 1),
        close_method: CloseMethod::OpretFirst,
    };
    let (fascia, _asset_beneficiaries, _, _) =
        wlt_1.color_psbt(&mut psbt, &mut meta, coloring_info.clone(), None);
    wlt_1.consume_fascia_custom_resolver(fascia.clone(), LNFasciaResolver {});
    wlt_1.debug_logs(contract_id, AllocationFilter::WalletAll);

    if update_witnesses_before_htlc {
        wlt_1.sync_and_update_witnesses(Some(pre_funding_height));
    }

    println!("\n6. fake HTLC TX");
    let txid = fascia.witness_id();
    let input_outpoint = Outpoint::new(txid, htlc_vout);
    let witness_info_0 = wlt_1.get_witness_info(None, None);
    let beneficiaries = vec![(witness_info_0.address(), witness_info_0.amount_sats)];
    let (mut psbt, mut meta) = wlt_1.construct_psbt_offchain(
        vec![(
            outpoint_bitcoin_to_bp(input_outpoint),
            htlc_btc_amt,
            htlc_witness_info.terminal(),
            htlc_witness_info.script_pubkey(),
        )],
        beneficiaries,
        None,
    );
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![input_outpoint],
                assignments: vec![AssetAssignment {
                    destination: AssetDestination::Witness(witness_info_0),
                    amount: htlc_rgb_amt,
                }],
            },
        )]),
        static_blinding: Some(666),
        nonce: Some(u64::MAX),
        close_method: CloseMethod::OpretFirst,
    };
    let (fascia, _asset_beneficiaries, _, _) =
        wlt_1.color_psbt(&mut psbt, &mut meta, coloring_info, None);
    wlt_1.consume_fascia_custom_resolver(fascia.clone(), LNFasciaResolver {});
    wlt_1.debug_logs(contract_id, AllocationFilter::WalletAll);

    // no problem: since the force-close tx will be updated to mined soon
    wlt_1.sync_and_update_witnesses(Some(pre_funding_height));

    println!("\n7. fake commitment TX (1 HTLC) on 2nd channel");
    let htlc_rgb_amt_2nd_chan = 10;
    let witness_info_0 = wlt_2.get_witness_info(Some(2000), None);
    let witness_info_1 = wlt_1.get_witness_info(None, None);
    let beneficiaries = vec![
        (witness_info_0.address(), witness_info_0.amount_sats),
        (witness_info_1.address(), witness_info_1.amount_sats),
        (htlc_witness_info.address(), htlc_witness_info.amount_sats),
    ];
    let (mut psbt, mut meta) = wlt_1.construct_psbt(vec![utxo_2], beneficiaries, None);
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![utxo_2],
                assignments: vec![
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_0),
                        amount: 20,
                    },
                    AssetAssignment {
                        destination: AssetDestination::Witness(witness_info_1),
                        amount: 270,
                    },
                    AssetAssignment {
                        destination: AssetDestination::Witness(htlc_witness_info.clone()),
                        amount: htlc_rgb_amt_2nd_chan,
                    },
                ],
            },
        )]),
        static_blinding: Some(666),
        nonce: Some(u64::MAX - 1),
        close_method: CloseMethod::OpretFirst,
    };
    let (fascia, _asset_beneficiaries, _, _) =
        wlt_1.color_psbt(&mut psbt, &mut meta, coloring_info, None);
    wlt_1.consume_fascia_custom_resolver(fascia.clone(), LNFasciaResolver {});
    wlt_1.debug_logs(contract_id, AllocationFilter::WalletAll);

    println!("\n8. broadcast old PSBT");
    let mut psbt_to_mine = if mine_first_same_bundle_witness {
        psbt_same_bundle_1
    } else {
        old_psbt
    };
    let tx = wlt_1.sign_finalize_extract(&mut psbt_to_mine);
    wlt_1.broadcast_tx(&tx);
    let txid = txid_bp_to_bitcoin(tx.txid());
    wlt_1.mine_tx(&txid, false);
    wlt_1.sync();
    wlt_1.update_witnesses(pre_funding_height, vec![txid]);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    wlt_1.send(
        &mut wlt_3,
        TransferType::Blinded,
        contract_id,
        500,
        1000,
        None,
    );

    println!("\n9. fake HTLC TX on 2nd channel");
    let txid = fascia.witness_id();
    let input_outpoint = Outpoint::new(txid, htlc_vout);
    let witness_info_0 = wlt_1.get_witness_info(None, None);
    let beneficiaries = vec![(witness_info_0.address(), witness_info_0.amount_sats)];
    let (mut psbt, mut meta) = wlt_1.construct_psbt_offchain(
        vec![(
            outpoint_bitcoin_to_bp(input_outpoint),
            htlc_btc_amt,
            htlc_witness_info.terminal(),
            htlc_witness_info.script_pubkey(),
        )],
        beneficiaries,
        None,
    );
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![input_outpoint],
                assignments: vec![AssetAssignment {
                    destination: AssetDestination::Witness(witness_info_0),
                    amount: htlc_rgb_amt_2nd_chan,
                }],
            },
        )]),
        static_blinding: Some(666),
        nonce: Some(u64::MAX),
        close_method: CloseMethod::OpretFirst,
    };
    let (fascia, _asset_beneficiaries, _, _) =
        wlt_1.color_psbt(&mut psbt, &mut meta, coloring_info, None);
    wlt_1.consume_fascia_custom_resolver(fascia.clone(), LNFasciaResolver {});
    wlt_1.debug_logs(contract_id, AllocationFilter::WalletAll);
}

#[rstest]
#[should_panic(expected = "InvoiceBeneficiaryWrongChainNet(BitcoinMainnet, BitcoinRegtest)")]
#[case(false)]
#[should_panic(expected = "ContractChainNetMismatch(BitcoinMainnet)")]
#[case(true)]
fn mainnet_wlt_receiving_test_asset(#[case] custom_invoice: bool) {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    // unsynced, so that no public mainnet indexer is queried
    let mut wlt_2 = BpTestWallet::new_mainnet();

    let contract_id = wlt_1.issue_nia(700, None);
    let schema_id = wlt_1.schema_id(contract_id);

    let utxo =
        Outpoint::from_str("bebcfcb200a17763f6932a6d6fca9448a4b46c5b737cc3810769a7403ef79ce6:0")
            .unwrap();
    let mut invoice = wlt_2.invoice(
        contract_id,
        schema_id,
        150,
        InvoiceType::Blinded(Some(utxo)),
    );
    if custom_invoice {
        invoice.beneficiary = XChainNet::BitcoinRegtest(invoice.beneficiary.into_inner());
    }
    // with the mainnet invoice, paying fails
    let (consignment, ..) = wlt_1.pay_full(invoice, Some(1000), None, true, None);
    // with the regtest invoice, the mainnet wallet rejects the regtest contract before resolving
    // anything, so neither a sync nor a resolver is needed
    wlt_2.accept_transfer_unsynced(consignment, None, &NoResolver);
}

#[test]
fn sync_mainnet_wlt() {
    initialize();

    let mut wlt_1 = BpTestWallet::new_mainnet();

    // sometimes this fails with a 'Too many requests' error when using esplora
    wlt_1.sync();
}

#[test]
fn collaborative_transfer() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let sats = 30_000;

    let utxo_0 = wlt_1.get_utxo(Some(sats));
    let contract_id = wlt_1.issue_nia(600, Some(&utxo_0));
    let schema_id = wlt_1.schema_id(contract_id);
    let (_, tx) = wlt_1.send(
        &mut wlt_2,
        TransferType::Witness,
        contract_id,
        200,
        18_000,
        None,
    );
    let utxo_1 = Outpoint::new(txid_bp_to_bitcoin(tx.txid()), 2); // change: 11_600 sat
    let utxo_2 = Outpoint::new(txid_bp_to_bitcoin(tx.txid()), 1); // transfered: 18_000 sat

    let mut psbt = BpPsbt::default();

    wlt_1.psbt_add_input(&mut psbt, outpoint_bitcoin_to_bp(utxo_1));
    wlt_2.psbt_add_input(&mut psbt, outpoint_bitcoin_to_bp(utxo_2));

    let witness_info = wlt_3.get_witness_info(Some(sats - 2 * DEFAULT_FEE_ABS), None);
    psbt.construct_output_expect(
        witness_info.script_pubkey(),
        Sats::from_sats(witness_info.amount_sats.unwrap()),
    );

    let coloring_info_1 = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![utxo_1],
                assignments: vec![AssetAssignment {
                    destination: AssetDestination::Witness(witness_info.clone()),
                    amount: 400,
                }],
            },
        )]),
        static_blinding: None,
        nonce: None,
        close_method: CloseMethod::OpretFirst,
    };
    let coloring_info_2 = ColoringInfo {
        asset_info_map: HashMap::from([(
            contract_id,
            AssetColoringInfo {
                input_outpoints: vec![utxo_2],
                assignments: vec![AssetAssignment {
                    destination: AssetDestination::Witness(witness_info),
                    amount: 200,
                }],
            },
        )]),
        static_blinding: None,
        nonce: None,
        close_method: CloseMethod::OpretFirst,
    };
    let mut meta = BpPsbtMeta {
        change_vout: None,
        change_terminal: None,
    };
    wlt_1.color_psbt_init(&mut psbt, &mut meta, coloring_info_1, None);
    let (fascia, beneficiaries, _, _) =
        wlt_2.color_psbt(&mut psbt, &mut meta, coloring_info_2, None);
    wlt_1.sign_finalize(&mut psbt);
    let tx = wlt_2.sign_finalize_extract(&mut psbt);
    wlt_1.broadcast_tx(&tx);

    let consignments = wlt_1.create_consignments(beneficiaries.clone(), tx.txid(), &fascia, None);
    assert_eq!(
        consignments,
        wlt_2.create_consignments(beneficiaries, tx.txid(), &fascia, None)
    );
    wlt_1.consume_fascia(fascia.clone(), tx.txid());
    wlt_2.consume_fascia(fascia, tx.txid());

    for consignment in consignments.into_values() {
        wlt_3.accept_transfer(consignment, None);
    }
    wlt_3.check_allocations(contract_id, schema_id, vec![200, 400], true);
    wlt_3.send(
        &mut wlt_1,
        TransferType::Witness,
        contract_id,
        600,
        sats - 4 * DEFAULT_FEE_ABS,
        None,
    );
    wlt_1.send(
        &mut wlt_2,
        TransferType::Witness,
        contract_id,
        600,
        sats - 6 * DEFAULT_FEE_ABS,
        None,
    );
}

#[test]
fn receive_from_unbroadcasted_transfer_to_blinded() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(600, None);
    let schema_id = wlt_1.schema_id(contract_id);

    let utxo = wlt_2.get_utxo(None);
    mine(false);
    let invoice = wlt_2.invoice(
        contract_id,
        schema_id,
        100,
        InvoiceType::Blinded(Some(utxo)),
    );
    // create transfer but do not broadcast its TX
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice.clone(), None, Some(500), false, None);
    let witness_id = tx.txid();

    struct OffchainResolver<'a, 'cons, const TRANSFER: bool> {
        witness_id: Txid,
        consignment: &'cons Consignment<TRANSFER>,
        fallback: &'a AnyResolver,
    }
    impl<const TRANSFER: bool> ResolveWitness for OffchainResolver<'_, '_, TRANSFER> {
        fn resolve_witness(&self, witness_id: Txid) -> Result<WitnessStatus, WitnessResolverError> {
            if witness_id != self.witness_id {
                return self.fallback.resolve_witness(witness_id);
            }
            self.consignment
                .bundled_witnesses()
                .find(|bw| bw.witness_id() == witness_id)
                .map(|p| p.tx.clone())
                .map_or_else(
                    || self.fallback.resolve_witness(witness_id),
                    |tx| Ok(WitnessStatus::Resolved(tx, WitnessOrd::Tentative)),
                )
        }
        fn check_chain_net(&self, _: ChainNet) -> Result<(), WitnessResolverError> {
            Ok(())
        }
    }

    let resolver = OffchainResolver {
        witness_id: txid_bp_to_bitcoin(witness_id),
        consignment: &consignment,
        fallback: &wlt_2.get_resolver(),
    };

    // wlt_2 use custom resolver to be able to send the assets even if transfer TX sending to
    // blinded UTXO has not been broadcasted
    wlt_2.accept_transfer_custom(consignment.clone(), None, &resolver);

    let invoice = wlt_3.invoice(contract_id, schema_id, 50, InvoiceType::Witness);
    let (consignment, tx, _, _) = wlt_2.pay_full(invoice, Some(2000), None, true, None);
    wlt_2.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);

    // consignment validation fails because it notices an unbroadcasted TX in the history
    let asset_schema = AssetSchema::from(consignment.schema_id());
    let asset_schema_rules = asset_schema.schema_rules();
    let validation_config = ValidationConfig {
        chain_net: wlt_3.chain_net(),
        ..Default::default()
    };
    let res = consignment
        .validate(
            &asset_schema_rules,
            &wlt_3.get_resolver(),
            &validation_config,
        )
        .unwrap_err();
    assert!(matches!(
        res,
        ValidationError::InvalidConsignment(Failure::SealNoPubWitness(_, _))
    ));
}

#[test]
fn check_fungible_history() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issue_supply = 600;

    let contract_id = wlt_1.issue_nia(issue_supply, None);

    wlt_1.debug_contracts();
    wlt_1.debug_history(contract_id, false);

    wlt_1.check_history_operation(&contract_id, None, OpDirection::Issued, issue_supply);

    let amt = 200;

    let (_, tx) = wlt_1.send(
        &mut wlt_2,
        TransferType::Witness,
        contract_id,
        amt,
        1000,
        None,
    );
    let txid = tx.txid();

    wlt_1.debug_history(contract_id, false);
    wlt_2.debug_history(contract_id, false);

    wlt_1.check_history_operation(&contract_id, Some(&txid), OpDirection::Sent, amt);

    wlt_2.check_history_operation(&contract_id, Some(&txid), OpDirection::Received, amt);
}

#[test]
fn send_to_oneself() {
    initialize();

    let mut wlt = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issue_supply = 600;

    let contract_id = wlt.issue_nia(issue_supply, None);
    let schema_id = wlt.schema_id(contract_id);

    let amt = 200;

    let invoice = wlt.invoice(contract_id, schema_id, amt, InvoiceType::Witness);

    let (consignment, tx, _, _) = wlt.pay_full(invoice.clone(), None, None, true, None);
    wlt.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt.accept_transfer(consignment, None);
    wlt.sync();

    wlt.debug_history(contract_id, false);
    let history = wlt.history(contract_id);
    // only issue operation is found, because self-transfers should not appear in history
    assert_eq!(history.len(), 1);

    wlt.debug_logs(contract_id, AllocationFilter::WalletAll);
    wlt.check_allocations(contract_id, schema_id, vec![amt, issue_supply - amt], true);
}

#[test]
fn reopen_persists_transfer_state() {
    initialize();

    let mut wlt = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issue_supply = 600;
    let contract_id = wlt.issue_nia(issue_supply, None);
    let schema_id = wlt.schema_id(contract_id);

    let amt = 200;
    let invoice = wlt.invoice(contract_id, schema_id, amt, InvoiceType::Witness);
    let (consignment, tx, _, _) = wlt.pay_full(invoice.clone(), None, None, true, None);
    wlt.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt.accept_transfer(consignment, None);
    wlt.sync();

    let history_before = wlt.history(contract_id);
    // only the issue operation is found, because self-transfers should not
    // appear in history (see `send_to_oneself`)
    assert_eq!(history_before.len(), 1);

    // Drop the live SQLite connection and re-open the stock from disk. This
    // exercises durability of everything a transfer writes beyond genesis:
    // the transition bundle, seal witness, tapret commitment and the index
    // edges (op->bundle, outpoint->opout, ...).
    wlt.reload_stock();

    // Owned-state allocations must read back identically through the fresh
    // connection (the change + the self-transferred amount).
    wlt.check_allocations(contract_id, schema_id, vec![amt, issue_supply - amt], true);

    // History reads go through the persisted bundles/witnesses/index; they
    // must survive the reopen unchanged.
    let history_after = wlt.history(contract_id);
    assert_eq!(history_after, history_before);
}

#[test]
fn tapret_opret_same_utxo() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Tr);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id_1 = wlt_1.issue_nia(600, None);
    let schema_id_1 = wlt_1.schema_id(contract_id_1);
    let contract_id_2 = wlt_2.issue_nia(800, None);
    let schema_id_2 = wlt_2.schema_id(contract_id_2);

    let utxo = wlt_3.get_utxo(None);
    mine(false);

    let invoice = wlt_3.invoice(
        contract_id_1,
        schema_id_1,
        100,
        InvoiceType::Blinded(Some(utxo)),
    );
    wlt_1.send_to_invoice(&mut wlt_3, invoice, Some(1000), None, None);

    let invoice = wlt_3.invoice(
        contract_id_2,
        schema_id_2,
        550,
        InvoiceType::Blinded(Some(utxo)),
    );
    wlt_2.send_to_invoice(&mut wlt_3, invoice, Some(1000), None, None);

    wlt_3.send(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id_1,
        70,
        1000,
        None,
    );

    let (consignment, _) = wlt_3.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id_2,
        20,
        1000,
        None,
    );

    // hijacking this scenario to test ops_dag construction during consignment creation
    // only for convenience, some history is needed to make meaningful checks
    let last_opid = *consignment
        .bundles
        .last()
        .unwrap()
        .bundle
        .known_transitions_opids()
        .iter()
        .last()
        .unwrap();
    let (alt_consignment, dag, _) = wlt_3
        .stock()
        .transfer_with_dag(contract_id_2, [], [], [last_opid], None, None)
        .unwrap();
    // a consignment does not record what it was requested for, so asking for the last
    // operation yields the same one as paying the invoice did
    assert_eq!(consignment, alt_consignment);
    // one node per operation, one edge per transition input:
    // 4 nodes: genesis, first, extra and second transitions
    // 3 edges: one input for each transition
    let all_spent = assert_dag_matches_consignment(&dag, &consignment);
    assert_eq!(dag.node_count(), 4);
    assert_eq!(dag.edge_count(), 3);

    // genesis has only one assignment
    let genesis_opid = OpId::from(*contract_id_2);
    let genesis_outputs = consignment
        .genesis
        .assignments
        .values()
        .map(|assigns| assigns.len_u16())
        .sum::<u16>();
    assert_eq!(genesis_outputs, 1);

    // terminal opouts are not spent by any operation of the consignment
    let last_transition = consignment
        .bundles
        .iter()
        .flat_map(|wb| wb.bundle.known_transitions.iter())
        .find(|kt| kt.opid == last_opid)
        .unwrap();
    let terminal_opouts = last_transition
        .transition
        .assignments
        .iter()
        .flat_map(|(ty, assigns)| (0..assigns.len_u16()).map(|no| Opout::new(last_opid, *ty, no)))
        .collect::<Vec<_>>();
    assert!(!terminal_opouts.is_empty());
    for opout in terminal_opouts {
        assert!(!all_spent.contains(&opout), "{opout} is spent");
    }

    // walking up from the last transition visits the whole history, genesis included
    let visited = dag_ancestors(&dag, last_opid);
    assert_eq!(visited.len(), dag.node_count());
    assert_eq!(visited.first(), Some(&last_opid));
    assert!(visited.contains(&genesis_opid));
}

#[test]
fn multiple_transitions_per_vin() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id_1 = wlt_1.issue_nia(600, None);
    let schema_id_1 = wlt_1.schema_id(contract_id_1);
    let contract_id_2 = wlt_1.issue_nia(800, None);
    let schema_id_2 = wlt_1.schema_id(contract_id_2);

    let utxo = wlt_2.get_utxo(None);
    mine(false);
    let invoice = wlt_2.invoice(
        contract_id_1,
        schema_id_1,
        100,
        InvoiceType::Blinded(Some(utxo)),
    );
    wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);
    let invoice = wlt_2.invoice(
        contract_id_1,
        schema_id_1,
        200,
        InvoiceType::Blinded(Some(utxo)),
    );
    wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);
    let invoice = wlt_2.invoice(
        contract_id_2,
        schema_id_2,
        550,
        InvoiceType::Blinded(Some(utxo)),
    );
    wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);

    // this will create an input_map with a vin associated to 2 transitions when moving
    // contract_id_1 automatically
    wlt_2.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id_2,
        500,
        1000,
        None,
    );

    wlt_2.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id_1,
        20,
        1000,
        None,
    );

    wlt_2.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id_1,
        250,
        1000,
        None,
    );
}

#[test]
fn tapret_commitments_on_beneficiary_output() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Tr);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Tr);

    let sats = 3000;
    let issued_amt = 600;

    let utxo = wlt_1.get_utxo(Some(sats));
    let contract_id = wlt_1.issue_nia(issued_amt, Some(&utxo));
    let schema_id = wlt_1.schema_id(contract_id);

    // put tapret commitment on beneficiary output
    let invoice_1 = wlt_2.invoice(
        contract_id,
        schema_id,
        issued_amt,
        InvoiceType::WitnessTapret,
    );
    let (consignment, tx) = wlt_1.send_to_invoice(
        &mut wlt_2,
        invoice_1.clone(),
        Some(sats - DEFAULT_FEE_ABS),
        None,
        None,
    );
    assert_eq!(tx.outputs.len(), 1);
    let mut beneficiary_script_1 = None;
    let mut beneficiary_address_1 = None;
    if let Beneficiary::WitnessVout(pay2vout, _) = invoice_1.beneficiary.into_inner() {
        beneficiary_script_1 = Some(script_buf_to_script_pubkey(pay2vout.to_script()));
        beneficiary_address_1 = Some(pay2vout.into_address(wlt_2.network()));
    }
    if tx.outputs().last().unwrap().script_pubkey != beneficiary_script_1.unwrap() {
        wlt_2.try_add_tapret_tweak(consignment.clone(), &txid_bp_to_bitcoin(tx.txid()));
        wlt_2.sync();
    } else {
        panic!("unexpected");
    }
    wlt_2.check_allocations(contract_id, schema_id, vec![issued_amt], false);

    // make sure that tapret commitment goes on bitcoin change if it exists
    let change_amt = 1;
    let amt = issued_amt - change_amt;
    let invoice_2 = wlt_1.invoice(contract_id, schema_id, amt, InvoiceType::WitnessTapret);
    let (_, tx) = wlt_2.send_to_invoice(&mut wlt_1, invoice_2.clone(), Some(1000), None, None);
    assert_eq!(tx.outputs.len(), 2);
    let mut beneficiary_script = None;
    if let Beneficiary::WitnessVout(pay2vout, _) = invoice_2.beneficiary.into_inner() {
        beneficiary_script = Some(script_buf_to_script_pubkey(pay2vout.to_script()));
    }
    assert_eq!(
        tx.outputs().last().unwrap().script_pubkey,
        beneficiary_script.unwrap()
    );
    wlt_1.check_allocations(contract_id, schema_id, vec![amt], false);
    wlt_2.check_allocations(contract_id, schema_id, vec![change_amt], false);

    // send back assets to allow invoice reuse at next step
    wlt_2.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id,
        change_amt,
        500,
        None,
    );
    wlt_1.check_allocations(contract_id, schema_id, vec![change_amt, amt], false);

    // invoice reuse to check multiple tweaks work
    let (consignment, tx) =
        wlt_1.send_to_invoice(&mut wlt_2, invoice_1.clone(), Some(100000600), None, None);
    assert_eq!(tx.outputs.len(), 1);
    let mut beneficiary_script_2 = None;
    if let Beneficiary::WitnessVout(pay2vout, _) = invoice_1.beneficiary.into_inner() {
        beneficiary_script_2 = Some(script_buf_to_script_pubkey(pay2vout.to_script()));
    }
    if tx.outputs().last().unwrap().script_pubkey != beneficiary_script_2.unwrap() {
        wlt_2.try_add_tapret_tweak(consignment.clone(), &txid_bp_to_bitcoin(tx.txid()));
        wlt_2.sync();
    } else {
        panic!("unexpected");
    }
    if let RgbDescr::TapretKey(tr) = wlt_2.descriptor() {
        assert_eq!(tr.tweaks.len(), 3);
        assert_eq!(tr.tweaks.values().flatten().count(), 4);
        // 2 tweaks on the same terminal
        assert!(tr.tweaks.iter().any(|(_, c)| c.len() == 2));
    } else {
        unreachable!()
    }
    wlt_2.check_allocations(contract_id, schema_id, vec![issued_amt], false);

    // send bitcoins to untweaked address
    let sats_pre = wlt_2.balance();
    fund_wallet(
        beneficiary_address_1.unwrap().to_string(),
        Some(sats),
        INSTANCE_1,
    );
    wlt_2.sync();
    let sats_post = wlt_2.balance();
    assert_eq!(sats_post, sats_pre + sats);
}

#[test]
fn pfa() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let (secret_key, public_key) = generate_keypair(&mut rand::rng());
    let pubkey = CompressedPublicKey::from_slice(&public_key.serialize()).unwrap();

    let utxo = wlt_1.get_utxo(None);

    let issued_amt_1 = 600;
    let contract_id_1 = wlt_1.issue_pfa(issued_amt_1, Some(&utxo), pubkey);
    let schema_id_1 = wlt_1.schema_id(contract_id_1);

    let issued_amt_2 = 400;
    let contract_id_2 = wlt_1.issue_pfa(issued_amt_2, Some(&utxo), pubkey);
    let schema_id_2 = wlt_1.schema_id(contract_id_2);

    let amt_1 = 42;
    wlt_1.send_pfa(
        &mut wlt_2,
        TransferType::Witness,
        contract_id_1,
        amt_1,
        secret_key,
    );

    let amt_2 = 66;
    wlt_1.send_pfa(
        &mut wlt_2,
        TransferType::Witness,
        contract_id_2,
        amt_2,
        secret_key,
    );

    wlt_1.check_allocations(
        contract_id_1,
        schema_id_1,
        vec![issued_amt_1 - amt_1],
        false,
    );
    wlt_2.check_allocations(contract_id_1, schema_id_1, vec![amt_1], false);
    wlt_1.check_allocations(
        contract_id_2,
        schema_id_2,
        vec![issued_amt_2 - amt_2],
        false,
    );
    wlt_2.check_allocations(contract_id_2, schema_id_2, vec![amt_2], false);
}

#[test]
fn ifa_inflation() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_supply = 999;
    let inflation_supply = 555;
    let inflation_outpoint = wlt_1.get_utxo(None);
    let contract_id = wlt_1.issue_ifa(
        issued_supply,
        None,
        vec![(inflation_outpoint, inflation_supply)],
    );

    wlt_1.send_ifa(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        issued_supply,
    );

    // first inflation
    let inflation_1_amt_1 = 300;
    let inflation_1_amt_2 = 200;
    wlt_1.inflate_ifa(
        contract_id,
        vec![inflation_outpoint],
        vec![inflation_1_amt_1, inflation_1_amt_2],
    );

    // send inflated asset
    wlt_1.check_allocations(
        contract_id,
        AssetSchema::Ifa,
        vec![inflation_1_amt_1, inflation_1_amt_2],
        false,
    );
    wlt_1.send_ifa(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        inflation_1_amt_1 + inflation_1_amt_2,
    );
    wlt_2.check_allocations(
        contract_id,
        AssetSchema::Ifa,
        vec![issued_supply, inflation_1_amt_1 + inflation_1_amt_2],
        false,
    );

    // second inflation
    let contract = wlt_1.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    let inflation_allocations = contract
        .inflation_allocations(AllocationFilter::Wallet.filter_for(&wlt_1))
        .map(|res| res.unwrap())
        .collect::<Vec<_>>();
    let inflation_outpoints = inflation_allocations
        .iter()
        .map(|oa| oa.seal.outpoint().unwrap())
        .collect::<Vec<_>>();
    let inflation_2_amt: u64 = inflation_allocations
        .iter()
        .map(|oa| oa.state.value())
        .sum();
    wlt_1.inflate_ifa(contract_id, inflation_outpoints, vec![inflation_2_amt]);

    // send inflated asset
    let total_circulating = issued_supply + inflation_1_amt_1 + inflation_1_amt_2 + inflation_2_amt;
    wlt_1.check_allocations(contract_id, AssetSchema::Ifa, vec![inflation_2_amt], false);
    wlt_1.send_ifa(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        inflation_2_amt,
    );
    wlt_2.check_allocations(
        contract_id,
        AssetSchema::Ifa,
        vec![
            issued_supply,
            inflation_1_amt_1 + inflation_1_amt_2,
            inflation_2_amt,
        ],
        false,
    );
    wlt_2.send_ifa(
        &mut wlt_3,
        TransferType::Blinded,
        contract_id,
        total_circulating,
    );
    wlt_1.check_allocations(contract_id, AssetSchema::Ifa, vec![], false);
    wlt_2.check_allocations(contract_id, AssetSchema::Ifa, vec![], false);
    wlt_3.check_allocations(
        contract_id,
        AssetSchema::Ifa,
        vec![total_circulating],
        false,
    );

    // check max supply has been reached, no more inflation allowed
    let contract = wlt_1.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    let max_supply = contract.max_supply().value();
    let total_issued_supply = contract.total_issued_supply().value();
    assert_eq!(max_supply, total_issued_supply);
    assert_eq!(max_supply, total_circulating);
    let inflation_allocations = contract
        .inflation_allocations(AllocationFilter::Wallet.filter_for(&wlt_1))
        .map(|res| res.unwrap())
        .collect::<Vec<_>>();
    let inflatable: u64 = inflation_allocations
        .iter()
        .map(|oa| oa.state.value())
        .sum();
    assert_eq!(inflatable, 0);
}

#[test]
fn ifa_zero_issuance_with_inflation() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    // issue zero assets
    let issued_supply = 0;
    let inflation_supply = 1000;
    let inflation_outpoint = wlt_1.get_utxo(None);
    let contract_id = wlt_1.issue_ifa(
        issued_supply,
        None,
        vec![(inflation_outpoint, inflation_supply)],
    );
    wlt_1.check_allocations(contract_id, AssetSchema::Ifa, vec![], false);

    // inflate the asset
    wlt_1.inflate_ifa(
        contract_id,
        vec![inflation_outpoint],
        vec![inflation_supply],
    );
    wlt_1.check_allocations(contract_id, AssetSchema::Ifa, vec![inflation_supply], false);

    // send inflated asset
    wlt_1.send_ifa(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        inflation_supply,
    );
    wlt_2.check_allocations(contract_id, AssetSchema::Ifa, vec![inflation_supply], false);
    wlt_1.check_allocations(contract_id, AssetSchema::Ifa, vec![], false);
}

#[test]
fn ifa_move_inflation_right() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_supply = 999;
    let inflation_supply = 555;
    let inflation_outpoint = wlt_1.get_utxo(None);
    let contract_id = wlt_1.issue_ifa(
        issued_supply,
        None,
        vec![(inflation_outpoint, inflation_supply)],
    );
    let schema_id = wlt_1.schema_id(contract_id);

    // partially move inflation right from wlt_1 to wlt_2
    let inflation_moved = 55;
    let inflation_moved_utxo = wlt_2.get_utxo(None);
    let mut invoice = wlt_2.invoice(
        contract_id,
        schema_id,
        inflation_moved,
        InvoiceType::Blinded(Some(inflation_moved_utxo)),
    );
    invoice.assignment_name = Some(FieldName::from_str("inflationAllowance").unwrap());
    wlt_1.send_ifa_to_invoice(&mut wlt_2, invoice);
    let contract = wlt_2.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    let inflation_allocations = contract
        .inflation_allocations(AllocationFilter::Wallet.filter_for(&wlt_2))
        .map(|res| res.unwrap())
        .collect::<Vec<_>>();
    let inflation_outpoints = inflation_allocations
        .iter()
        .map(|oa| oa.seal.outpoint().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(inflation_outpoints.len(), 1);
    assert_eq!(inflation_outpoints[0], inflation_moved_utxo);
    assert_eq!(
        inflation_allocations
            .iter()
            .map(|oa| oa.state.value())
            .sum::<u64>(),
        inflation_moved
    );

    // inflate asset with wlt_2
    wlt_2.inflate_ifa(
        contract_id,
        vec![inflation_moved_utxo],
        vec![inflation_moved],
    );
    let contract = wlt_2.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    assert_eq!(
        contract.total_issued_supply().value(),
        issued_supply + inflation_moved
    );

    // inflate asset with wlt_1
    let contract = wlt_1.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    let inflation_change_utxo = contract
        .inflation_allocations(AllocationFilter::Wallet.filter_for(&wlt_1))
        .map(|res| res.unwrap())
        .map(|oa| oa.seal.outpoint().unwrap())
        .collect::<Vec<_>>()[0];
    let inflation_change = inflation_supply - inflation_moved;
    wlt_1.inflate_ifa(
        contract_id,
        vec![inflation_change_utxo],
        vec![inflation_change],
    );
    let contract = wlt_1.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    let wlt_1_amt = issued_supply + inflation_change;
    assert_eq!(contract.total_issued_supply().value(), wlt_1_amt);

    // wlt_1 sends all to wlt_2
    wlt_1.send_ifa(&mut wlt_2, TransferType::Blinded, contract_id, wlt_1_amt);
    wlt_1.check_allocations(contract_id, AssetSchema::Ifa, vec![], false);
    wlt_2.check_allocations(
        contract_id,
        AssetSchema::Ifa,
        vec![wlt_1_amt, inflation_moved],
        false,
    );

    // check max supply has been reached, no more inflation allowed
    let contract = wlt_2.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    let max_supply = contract.max_supply().value();
    let total_issued_supply = contract.total_issued_supply().value();
    assert_eq!(max_supply, total_issued_supply);
    assert_eq!(max_supply, wlt_1_amt + inflation_moved);
    let inflation_allocations = contract
        .inflation_allocations(AllocationFilter::Wallet.filter_for(&wlt_2))
        .map(|res| res.unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        inflation_allocations
            .iter()
            .map(|oa| oa.state.value())
            .sum::<u64>(),
        0
    );
}

#[test]
fn ifa_burn() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_amt = 999;
    let infl_utxo = wlt_1.get_utxo(None);
    let contract_id = wlt_1.issue_ifa(issued_amt, None, vec![(infl_utxo, 100)]);
    let schema_id = wlt_1.schema_id(contract_id);

    let mut amt_asset = 300;
    let utxo = wlt_2.get_utxo(None);
    wlt_1.send_ifa(
        &mut wlt_2,
        InvoiceType::Blinded(Some(utxo)),
        contract_id,
        amt_asset,
    );
    let mut amt_infl = 60;
    let mut invoice = wlt_2.invoice(
        contract_id,
        schema_id,
        amt_infl,
        InvoiceType::Blinded(Some(utxo)),
    );
    invoice.assignment_name = Some(fname!("inflationAllowance"));
    wlt_1.send_to_invoice(&mut wlt_2, invoice, None, None, None);

    // partial burn assets
    wlt_2.check_allocations(contract_id, AssetSchema::Ifa, vec![amt_asset], false);
    let utxos = wlt_2.list_unspent_outpoints();
    let burn_amt_asset = 99;
    let burn_amt_infl = 12;
    wlt_2.burn_ifa(
        contract_id,
        utxos,
        Some(map! {OS_ASSET => burn_amt_asset, OS_INFLATION => burn_amt_infl}),
    );
    amt_asset -= burn_amt_asset;
    amt_infl -= burn_amt_infl;

    wlt_2.debug_logs(contract_id, AllocationFilter::Wallet);
    let utxo = wlt_1.get_utxo(None);
    wlt_2.send_ifa(
        &mut wlt_1,
        InvoiceType::Blinded(Some(utxo)),
        contract_id,
        amt_asset,
    );
    let mut invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt_infl,
        InvoiceType::Blinded(Some(utxo)),
    );
    invoice.assignment_name = Some(fname!("inflationAllowance"));
    wlt_2.send_to_invoice(&mut wlt_1, invoice, None, None, None);

    // partial burn of asset allocation, inflation is burned in full
    let utxos = wlt_1.list_unspent_outpoints();
    wlt_1.burn_ifa(contract_id, utxos, Some(map! {OS_ASSET => 16}));
    wlt_1.debug_logs(contract_id, AllocationFilter::Wallet);
    // burn remaining asset allocation
    let utxos = wlt_1.list_unspent_outpoints();
    let (consignment, _) = wlt_1.burn_ifa(contract_id, utxos, None);
    let last_transition = consignment
        .bundles
        .iter()
        .last()
        .unwrap()
        .bundle
        .known_transitions
        .iter()
        .last()
        .unwrap()
        .transition
        .clone();
    assert!(last_transition.transition_type == TS_BURN);
    wlt_1.check_allocations(contract_id, AssetSchema::Ifa, vec![], false);
    wlt_2.check_allocations(contract_id, AssetSchema::Ifa, vec![], false);

    // Burned amounts are global state, so they can be read straight off the contract.
    let ifa = wlt_1.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    for assignment_type in [OS_ASSET, OS_INFLATION] {
        let amounts = ifa.burn_amounts(&assignment_type);
        // A burn that does not touch this assignment type records nothing at all, rather than
        // an entry of zero - the reason the burned amount is NoneOrOnce.
        assert!(
            amounts.iter().all(|a| a.value() > 0),
            "zero entry in {assignment_type} burn history: {amounts:?}"
        );
        assert_eq!(
            ifa.total_burned(&assignment_type),
            amounts.iter().copied().sum::<Amount>()
        );
    }
    // wlt_1 burned 16 and then the whole remaining allocation. Burns have no change, so the
    // onward transfer spends the split before wlt_2's burn of 99, which wlt_1 never receives.
    assert_eq!(
        ifa.total_burned(&OS_ASSET),
        Amount::from(issued_amt - burn_amt_asset)
    );
    let ifa = wlt_2.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    assert_eq!(ifa.total_burned(&OS_ASSET), Amount::from(burn_amt_asset));
}

#[test]
fn ifa_partial_burn_from_fascia() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_amt = 999;
    let contract_id = wlt_1.issue_ifa(issued_amt, None, vec![]);

    // a transfer puts a bundle in the history of the burn
    let amt = 300;
    wlt_1.send_ifa(&mut wlt_2, InvoiceType::Witness, contract_id, amt);

    // the burn spends the split preceding it in the same bundle, which the consignment made from
    // the fascia must order before the bundle is stored
    let burn_amt = 99;
    let utxos = wlt_2.list_unspent_outpoints();
    let (consignment, _) =
        wlt_2.burn_ifa_from_fascia(contract_id, utxos, Some(map! {OS_ASSET => burn_amt}));
    assert_eq!(consignment.bundles.len(), 2);
    wlt_2.check_allocations(contract_id, AssetSchema::Ifa, vec![amt - burn_amt], false);
    let ifa = wlt_2.contract_wrapper::<InflatableFungibleAsset>(contract_id);
    assert_eq!(ifa.total_burned(&OS_ASSET), Amount::from(burn_amt));
}

#[should_panic(expected = "InputMapTransitionMismatch")]
#[test]
fn extra_known_transition() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_amt = 900;
    let contract_id = wlt_1.issue_nia(issued_amt, None);
    let asset_schema = wlt_1.asset_schema(contract_id);
    let schema_id = wlt_1.schema_id(contract_id);
    let contract = wlt_1.stock().contract_data(contract_id).unwrap();
    let assignment_type = contract
        .rules
        .schema()
        .assignment_types_for_state(asset_schema.default_state_type())[0];
    let transition_type = contract
        .rules
        .schema()
        .default_transition_for_assignment(assignment_type);

    let utxo_1 = wlt_1.get_utxo(Some(8000));
    let amt_0 = 500;
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt_0,
        InvoiceType::Blinded(Some(utxo_1)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer(consignment, None);
    wlt_1.sync();

    let (base_consignment, tx) = wlt_1.send(
        &mut wlt_2,
        InvoiceType::Blinded(None),
        contract_id,
        amt_0,
        1000,
        None,
    );
    let base_txid = txid_bp_to_bitcoin(tx.txid());

    // allocate additional assets on spent utxo_1
    let amt_1 = 400;
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt_1,
        InvoiceType::Blinded(Some(utxo_1)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer(consignment, None);
    wlt_1.sync();

    let (opout, _) = wlt_1
        .contract_assignments_for(contract_id, vec![utxo_1])
        .into_values()
        .flat_map(|s| s.into_iter())
        .find(|(_, s)| match s {
            AllocatedState::Amount(a) => a.as_u64() == amt_1,
            _ => {
                panic!("unexpected allocatedState");
            }
        })
        .unwrap();

    let mut new_consignment = base_consignment.clone();
    let mut bundles = base_consignment.bundles.release().clone();

    let mut transition_builder = wlt_1
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let state = asset_schema.allocated_state(amt_1);
    transition_builder = transition_builder.add_input(opout, state.clone()).unwrap();
    let secret_seal = wlt_2.get_secret_seal(None, None);
    transition_builder = transition_builder
        .add_owned_state_raw(*assignment_type, BuilderSeal::Concealed(secret_seal), state)
        .unwrap();
    let new_transition = transition_builder.complete_transition().unwrap();
    let new_opid = new_transition.id();

    let new_bundle = bundles
        .iter_mut()
        .find(|b| b.witness_id() == base_txid)
        .unwrap();
    let bundle_id = new_bundle.bundle.bundle_id();
    new_bundle
        .bundle
        .known_transitions
        .push(KnownTransition::new(new_opid, new_transition))
        .unwrap();
    assert_eq!(bundle_id, new_bundle.bundle.bundle_id());
    assert!(new_bundle.bundle.known_transitions_contain_opid(&new_opid));
    new_consignment.bundles = LargeVec::from_checked(bundles);

    wlt_2.accept_transfer(new_consignment, None);
}

#[should_panic(expected = "InputMapTransitionMismatch")]
#[test]
fn uncommitted_input_opout() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_amt = 900;
    let contract_id = wlt_1.issue_nia(issued_amt, None);
    let schema_id = wlt_1.schema_id(contract_id);

    // split issued amount into 2 opouts
    let amt_0 = 500;
    let invoice = wlt_1.invoice(contract_id, schema_id, amt_0, InvoiceType::Witness);
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer(consignment, None);
    wlt_1.sync();

    // merge the 2 allocation to send to wlt_2
    let invoice = wlt_2.invoice(contract_id, schema_id, issued_amt, InvoiceType::Witness);
    let (mut psbt, _, mut consignment) = wlt_1.pay_invoice(invoice, None, None);
    let prev_txids = consignment
        .bundles
        .iter()
        .map(|wb| wb.witness_id())
        .collect::<HashSet<_>>();

    // remove commitment to one of the spent opouts
    consignment.modify_bundle(txid_bp_to_bitcoin(psbt.txid()), |witness_bundle| {
        let mut input_map = witness_bundle.bundle.input_map.clone().release();
        input_map.pop_last();
        witness_bundle.bundle.input_map = NonEmptyOrdMap::from_checked(input_map);
        let tx = tx_bitcoin_to_bp(witness_bundle.tx.clone());
        let mut witness_psbt = BpPsbt::from_tx(tx);
        let idx = witness_psbt
            .outputs()
            .find(|o| o.script.is_op_return())
            .unwrap()
            .index();
        let contract_id = witness_bundle
            .bundle
            .known_transitions
            .last()
            .unwrap()
            .transition
            .contract_id;
        let protocol_id = mpc::ProtocolId::from(contract_id);
        let message = mpc::Message::from(witness_bundle.bundle.bundle_id());
        witness_psbt.output_mut(idx).unwrap().script = ScriptPubkey::op_return(&[]);
        witness_psbt.output_mut(idx).unwrap().set_opret_host();
        witness_psbt
            .output_mut(idx)
            .unwrap()
            .set_mpc_message(protocol_id, message)
            .unwrap();
        let (commitment, proof) = witness_psbt.output_mut(idx).unwrap().mpc_commit().unwrap();
        witness_psbt
            .output_mut(idx)
            .unwrap()
            .opret_commit(commitment)
            .unwrap();
        witness_psbt.output_mut(idx).unwrap().script =
            ScriptPubkey::op_return(&commitment.to_byte_array());
        let witness: Tx = witness_psbt.to_unsigned_tx().into();
        witness_bundle.anchor.mpc_proof = proof.to_merkle_proof(protocol_id).unwrap();
        witness_bundle.tx = tx_bp_to_bitcoin(witness.clone());
    });
    let tx = consignment
        .bundles
        .iter()
        .find(|wb| !prev_txids.contains(&wb.witness_id()))
        .map(|wb| &wb.tx)
        .unwrap();
    let opret_script = tx
        .output
        .iter()
        .find(|o| o.script_pubkey.is_op_return())
        .unwrap()
        .script_pubkey
        .clone();
    psbt.outputs_mut()
        .find(|o| o.script.is_op_return())
        .unwrap()
        .script = script_buf_to_script_pubkey(opret_script);
    assert_eq!(tx.compute_txid(), txid_bp_to_bitcoin(psbt.txid()));
    let new_tx = wlt_1.sign_finalize_extract(&mut psbt);
    wlt_1.broadcast_tx(&new_tx);
    wlt_2.accept_transfer(consignment, None);
}

#[test]
fn concealed_known_transition() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_amt = 700;
    let contract_id = wlt_1.issue_nia(issued_amt, None);
    let asset_schema = wlt_1.asset_schema(contract_id);
    let schema_id = wlt_1.schema_id(contract_id);
    let contract = wlt_1.stock().contract_data(contract_id).unwrap();
    let assignment_type = contract
        .rules
        .schema()
        .assignment_types_for_state(asset_schema.default_state_type())[0];
    let transition_type = contract
        .rules
        .schema()
        .default_transition_for_assignment(assignment_type);

    // prepare 2 allocations on utxo
    let utxo = wlt_1.get_utxo(None);

    let amt_1 = 300;
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt_1,
        InvoiceType::Blinded(Some(utxo)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer(consignment, None);
    wlt_1.sync();

    let amt_2 = 400;
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt_2,
        InvoiceType::Blinded(Some(utxo)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer(consignment, None);
    wlt_1.sync();

    // retrieve the two opouts on utxo
    let allocations = wlt_1
        .contract_assignments_for(contract_id, vec![utxo])
        .into_values()
        .flat_map(|v| v.into_iter())
        .collect::<Vec<_>>();
    assert_eq!(allocations.len(), 2);
    let (opout_1, amt_1) = if let (opout, AllocatedState::Amount(state)) = allocations[0] {
        (opout, state.as_u64())
    } else {
        panic!("unexpected state type");
    };
    let (opout_2, amt_2) = if let (opout, AllocatedState::Amount(state)) = allocations[1] {
        (opout, state.as_u64())
    } else {
        panic!("unexpected state type");
    };

    // construct transaction committing to bundle with missing transition
    let btc_change = wlt_1.get_address();
    let (mut psbt, _) = wlt_1.construct_psbt(vec![utxo], vec![(btc_change, None)], None);
    psbt.construct_output_expect(ScriptPubkey::op_return(&[]), Sats::ZERO);
    psbt.output_mut(1).unwrap().set_opret_host();
    psbt.set_rgb_close_method(CloseMethod::OpretFirst);

    // 1st transition
    let mut transition_builder = wlt_1
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let state = asset_schema.allocated_state(amt_1);
    transition_builder = transition_builder
        .add_input(opout_1, state.clone())
        .unwrap();
    let secret_seal_1 = wlt_2.get_secret_seal(None, None);
    let seal_1 = BuilderSeal::Concealed(secret_seal_1);
    transition_builder = transition_builder
        .add_owned_state_raw(*assignment_type, seal_1, state)
        .unwrap();
    let transition = transition_builder.complete_transition().unwrap();
    for opout in transition.inputs() {
        // this is not necessary since it's done by push_rgb_transition,
        // but it shows that it's idempotent
        psbt.set_rgb_contract_consumer(contract_id, opout, transition.id())
            .unwrap();
    }
    psbt.push_rgb_transition(transition).unwrap();

    // 2nd transition
    let mut transition_builder = wlt_1
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let state = asset_schema.allocated_state(amt_2);
    transition_builder = transition_builder
        .add_input(opout_2, state.clone())
        .unwrap();
    let secret_seal_2 = wlt_2.get_secret_seal(None, None);
    let seal_2 = BuilderSeal::Concealed(secret_seal_2);
    transition_builder = transition_builder
        .add_owned_state_raw(*assignment_type, seal_2, state)
        .unwrap();
    let transition = transition_builder.complete_transition().unwrap();
    let opid_2 = transition.id();
    for opout in transition.inputs() {
        psbt.set_rgb_contract_consumer(contract_id, opout, opid_2)
            .unwrap();
    }
    // we don't push this transition to keep it concealed

    psbt.set_as_unmodifiable();
    let mut fascia = psbt.rgb_commit().unwrap();
    let witness_id = psbt.txid();
    let tx = wlt_1.sign_finalize_extract(&mut psbt);
    // update fascia with signed tx so it will be included in consignment
    fascia.update_witness_tx(tx_bp_to_bitcoin(tx));

    let mut beneficiaries = AssetBeneficiariesMap::new();
    beneficiaries.insert(contract_id, vec![seal_1]);
    let consignment = wlt_1
        .create_consignments(beneficiaries, witness_id, &fascia, None)
        .into_values()
        .next()
        .unwrap();
    wlt_1.consume_fascia(fascia, witness_id);

    // ensure the consignment contains the bundle with missing transition
    let bundle = consignment
        .bundles
        .iter()
        .find(|wb| wb.bundle.input_map_opids().contains(&opid_2))
        .unwrap();
    assert!(!bundle.bundle.known_transitions_contain_opid(&opid_2));

    wlt_2.broadcast_tx(&tx_bitcoin_to_bp(
        consignment.bundles.last().unwrap().tx.clone(),
    ));
    wlt_2.sync();
    wlt_2.accept_transfer(consignment, None);
}

#[test]
fn accept_bundle_missing_transitions() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_amt = 700;
    let contract_id = wlt_1.issue_nia(issued_amt, None);
    let asset_schema = wlt_1.asset_schema(contract_id);
    let schema_id = wlt_1.schema_id(contract_id);
    let contract = wlt_1.stock().contract_data(contract_id).unwrap();
    let assignment_type = contract
        .rules
        .schema()
        .assignment_types_for_state(asset_schema.default_state_type())[0];
    let transition_type = contract
        .rules
        .schema()
        .default_transition_for_assignment(assignment_type);

    // split into 2 allocations
    let utxo_1 = wlt_1.get_utxo(None);
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        300,
        InvoiceType::Blinded(Some(utxo_1)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer(consignment.clone(), None);
    wlt_1.sync();

    // construct bundle that will be omitted in first validation
    let utxo_2 = wlt_1.get_utxo(None);
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        400,
        InvoiceType::Blinded(Some(utxo_2)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer(consignment.clone(), None);
    wlt_1.sync();

    // retrieve the two opouts on utxo
    let allocations = wlt_1
        .contract_assignments_for(contract_id, vec![utxo_1])
        .into_values()
        .flat_map(|v| v.into_iter())
        .collect::<Vec<_>>();
    assert_eq!(allocations.len(), 1);
    let (opout_1, amt_1) = if let (opout, AllocatedState::Amount(state)) = allocations[0] {
        (opout, state.as_u64())
    } else {
        panic!("unexpected state type");
    };
    let allocations = wlt_1
        .contract_assignments_for(contract_id, vec![utxo_2])
        .into_values()
        .flat_map(|v| v.into_iter())
        .collect::<Vec<_>>();
    assert_eq!(allocations.len(), 1);
    let (opout_2, amt_2) = if let (opout, AllocatedState::Amount(state)) = allocations[0] {
        (opout, state.as_u64())
    } else {
        panic!("unexpected state type");
    };

    // construct bundle that will be accepted twice, first with missing transition
    let btc_change = wlt_1.get_address();
    let (mut psbt, _) = wlt_1.construct_psbt(vec![utxo_1, utxo_2], vec![(btc_change, None)], None);
    psbt.construct_output_expect(ScriptPubkey::op_return(&[]), Sats::ZERO);
    psbt.output_mut(1).unwrap().set_opret_host();
    psbt.set_rgb_close_method(CloseMethod::OpretFirst);

    // 1st transition (revealed)
    let mut transition_builder = wlt_1
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let state = asset_schema.allocated_state(amt_1);
    transition_builder = transition_builder
        .add_input(opout_1, state.clone())
        .unwrap();
    let secret_seal_1 = wlt_2.get_secret_seal(None, None);
    let seal_1 = BuilderSeal::Concealed(secret_seal_1);
    transition_builder = transition_builder
        .add_owned_state_raw(*assignment_type, seal_1, state)
        .unwrap();
    let transition = transition_builder.complete_transition().unwrap();
    let opid_1 = transition.id();
    psbt.push_rgb_transition(transition).unwrap();

    // 2nd transition (concealed at first, revealed later)
    let mut transition_builder = wlt_1
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let state = asset_schema.allocated_state(amt_2);
    transition_builder = transition_builder
        .add_input(opout_2, state.clone())
        .unwrap();
    let secret_seal_2 = wlt_3.get_secret_seal(None, None);
    let seal_2 = BuilderSeal::Concealed(secret_seal_2);
    transition_builder = transition_builder
        .add_owned_state_raw(*assignment_type, seal_2, state)
        .unwrap();
    let transition = transition_builder.complete_transition().unwrap();
    let opid_2 = transition.id();
    psbt.push_rgb_transition(transition).unwrap();

    psbt.set_as_unmodifiable();
    let fascia = psbt.rgb_commit().unwrap();
    let witness_id = psbt.txid();
    let tx = wlt_1.sign_finalize_extract(&mut psbt);
    wlt_1.broadcast_tx(&tx);
    wlt_2.sync();

    let mut beneficiaries = AssetBeneficiariesMap::new();
    beneficiaries.insert(contract_id, vec![seal_1]);
    let consignment_1 = wlt_1
        .create_consignments(beneficiaries, witness_id, &fascia, None)
        .into_values()
        .next()
        .unwrap();
    assert!(
        consignment_1
            .bundles
            .iter()
            .all(|wb| !wb.bundle.known_transitions_opids().contains(&opid_2))
    );
    //wlt_2 accepts bundle with opid_1 revealed and opid_2 concealed
    wlt_2.accept_transfer(consignment_1, None);

    let mut beneficiaries = AssetBeneficiariesMap::new();
    beneficiaries.insert(contract_id, vec![seal_2]);
    let consignment_2 = wlt_1
        .create_consignments(beneficiaries, witness_id, &fascia, None)
        .into_values()
        .next()
        .unwrap();
    assert!(
        consignment_2
            .bundles
            .iter()
            .all(|wb| !wb.bundle.known_transitions_opids().contains(&opid_1))
    );
    wlt_1.consume_fascia(fascia, witness_id);
    // wlt_3 accepts the same bundle with opid_1 concealed and opid_2 revealed
    wlt_3.accept_transfer(consignment_2, None);

    let _ = wlt_3.send(
        &mut wlt_2,
        InvoiceType::Blinded(None),
        contract_id,
        amt_2,
        0,
        None,
    );

    // wlt_2 can spend allocation from both opid_1 and opid_2
    wlt_2.check_allocations(contract_id, asset_schema, vec![amt_1, amt_2], false);
    wlt_2.send(
        &mut wlt_1,
        InvoiceType::Blinded(None),
        contract_id,
        amt_1 + amt_2,
        0,
        None,
    );
}

#[test]
fn unordered_transitions_within_bundle() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let utxo_0 = wlt_1.get_utxo(Some(8000));
    let issued_amt = 666;
    let contract_id = wlt_1.issue_nia(issued_amt, Some(&utxo_0));
    let asset_schema = wlt_1.asset_schema(contract_id);
    let contract = wlt_1.wallet.stock().contract_data(contract_id).unwrap();
    let assignment_type = contract
        .rules
        .schema()
        .assignment_types_for_state(asset_schema.default_state_type())[0];
    let transition_type = contract
        .rules
        .schema()
        .default_transition_for_assignment(assignment_type);

    let utxo_1 = wlt_1.get_utxo(Some(7000));

    let utxo_2 = wlt_2.get_utxo(None);
    let btc_change = wlt_1.get_address();
    let (mut psbt, _) = wlt_1.construct_psbt(vec![utxo_0, utxo_1], vec![(btc_change, None)], None);
    psbt.construct_output_expect(ScriptPubkey::op_return(&[]), Sats::ZERO);
    psbt.output_mut(1).unwrap().set_opret_host();
    psbt.set_rgb_close_method(CloseMethod::OpretFirst);

    let mut beneficiaries = AssetBeneficiariesMap::new();
    let mut transition_builder = wlt_1
        .wallet
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let opout = Opout::new(
        OpId::copy_from_slice(contract_id.as_slice()).unwrap(),
        *assignment_type,
        0,
    );
    let state = asset_schema.allocated_state(issued_amt);
    transition_builder = transition_builder.add_input(opout, state.clone()).unwrap();
    let seal = BuilderSeal::Revealed(GraphSeal::rand_from(utxo_1));
    transition_builder = transition_builder
        .add_owned_state_raw(*assignment_type, seal, state)
        .unwrap();
    beneficiaries.push((contract_id, vec![seal]));
    let transition_1 = transition_builder.complete_transition().unwrap();
    let opid_1 = transition_1.id();
    psbt.push_rgb_transition(transition_1).unwrap();

    let mut transition_builder = wlt_1
        .wallet
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let opout = Opout::new(opid_1, *assignment_type, 0);
    let state = asset_schema.allocated_state(issued_amt);
    transition_builder = transition_builder.add_input(opout, state.clone()).unwrap();
    let seal = BuilderSeal::Concealed(wlt_2.get_secret_seal(Some(utxo_2), None));
    transition_builder = transition_builder
        .add_owned_state_raw(*assignment_type, seal, state)
        .unwrap();
    beneficiaries.push((contract_id, vec![seal]));
    let mut transition_2 = transition_builder.clone().complete_transition().unwrap();
    // mine transition_2 until its opid is lower than transition_1
    while opid_1 < transition_2.id() {
        transition_2.nonce -= 1;
    }
    psbt.push_rgb_transition(transition_2).unwrap();
    psbt.set_as_unmodifiable();
    let fascia = psbt.rgb_commit().unwrap();
    let witness_id = psbt.txid();

    let tx = wlt_1.sign_finalize_extract(&mut psbt);
    wlt_1.broadcast_tx(&tx);
    wlt_2.sync();

    let consignments = wlt_1.create_consignments(beneficiaries, witness_id, &fascia, None);
    wlt_1.consume_fascia(fascia, witness_id);
    for (_, consignment) in consignments {
        wlt_2.accept_transfer(consignment, None);
    }

    wlt_2.send(
        &mut wlt_1,
        InvoiceType::Witness,
        contract_id,
        issued_amt,
        1000,
        None,
    );
}

#[should_panic(expected = "InputMapTransitionMismatch")]
#[test]
fn transition_spending_uncommitted_opout() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_amt = 700;
    let contract_id = wlt_1.issue_nia(issued_amt, None);
    let asset_schema = wlt_1.asset_schema(contract_id);
    let schema_id = wlt_1.schema_id(contract_id);
    let contract = wlt_1.stock().contract_data(contract_id).unwrap();
    let assignment_type = contract
        .rules
        .schema()
        .assignment_types_for_state(asset_schema.default_state_type())[0];
    let transition_type = contract
        .rules
        .schema()
        .default_transition_for_assignment(assignment_type);

    // split into 2 allocations on a single utxo
    let utxo_1 = wlt_1.get_utxo(None);
    let amt_1 = 300;
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt_1,
        InvoiceType::Blinded(Some(utxo_1)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer(consignment.clone(), None);
    let amt_2 = 400;
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt_2,
        InvoiceType::Blinded(Some(utxo_1)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer(consignment.clone(), None);
    wlt_1.sync();

    // construct bundle with 2 transitions, one per allocation
    let btc_change = wlt_1.get_address();
    let (mut psbt, _) = wlt_1.construct_psbt(vec![utxo_1], vec![(btc_change, None)], None);
    psbt.construct_output_expect(ScriptPubkey::op_return(&[]), Sats::ZERO);
    psbt.output_mut(1).unwrap().set_opret_host();
    psbt.set_rgb_close_method(CloseMethod::OpretFirst);

    let mut beneficiaries = AssetBeneficiariesMap::new();
    // transition 1: spends opid_1 and will be concealed
    let (opout_1, _) = wlt_1
        .contract_assignments_for(contract_id, vec![utxo_1])
        .into_values()
        .flat_map(|s| s.into_iter())
        .find(|(_, s)| match s {
            AllocatedState::Amount(a) => a.as_u64() == amt_1,
            _ => {
                panic!("unexpected allocatedState");
            }
        })
        .unwrap();
    let mut transition_builder = wlt_1
        .wallet
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let state = asset_schema.allocated_state(amt_1);
    transition_builder = transition_builder
        .add_input(opout_1, state.clone())
        .unwrap();
    let seal = BuilderSeal::Concealed(wlt_2.get_secret_seal(None, None));
    transition_builder = transition_builder
        .add_owned_state_raw(*assignment_type, seal, state)
        .unwrap();
    let transition_1 = transition_builder.complete_transition().unwrap();
    let opid_1 = transition_1.id();

    // transition 2: spends opid_1+opid_2 and will be revealed
    let (opout_2, _) = wlt_1
        .contract_assignments_for(contract_id, vec![utxo_1])
        .into_values()
        .flat_map(|s| s.into_iter())
        .find(|(_, s)| match s {
            AllocatedState::Amount(a) => a.as_u64() == amt_2,
            _ => {
                panic!("unexpected allocatedState");
            }
        })
        .unwrap();
    let mut transition_builder = wlt_1
        .wallet
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    transition_builder = transition_builder
        .add_input(opout_1, asset_schema.allocated_state(amt_1))
        .unwrap();
    transition_builder = transition_builder
        .add_input(opout_2, asset_schema.allocated_state(amt_2))
        .unwrap();
    let seal = BuilderSeal::Concealed(wlt_3.get_secret_seal(None, None));
    transition_builder = transition_builder
        .add_owned_state_raw(
            *assignment_type,
            seal,
            asset_schema.allocated_state(amt_1 + amt_2),
        )
        .unwrap();
    beneficiaries.push((contract_id, vec![seal]));
    let transition_2 = transition_builder.complete_transition().unwrap();
    let _opid_2 = transition_2.id();

    psbt.push_rgb_transition(transition_2).unwrap();
    // override input map to obtain { opout_1 => opid_1, opout_2 => opid_2 }
    let key = PropKey::rgb_consumed_by(contract_id);
    let existing_data = psbt.proprietary(&key).unwrap();
    let mut items = OpoutAndOpids::deserialize(existing_data).unwrap();
    items.insert(opout_1, opid_1);
    psbt.insert_proprietary(key, items.serialize().into());

    psbt.set_as_unmodifiable();
    let fascia = psbt.rgb_commit().unwrap();
    let witness_id = psbt.txid();
    let tx = wlt_1.sign_finalize_extract(&mut psbt);
    wlt_1.broadcast_tx(&tx);
    wlt_2.sync();

    let consignments = wlt_1.create_consignments(beneficiaries, witness_id, &fascia, None);
    wlt_1.consume_fascia(fascia, witness_id);
    for (_, consignment) in consignments {
        wlt_3.accept_transfer(consignment, None);
    }
}

#[rstest]
fn multiasset_transfer() {
    initialize();

    let wlt_desc = DescriptorType::Tr;
    let mut wlt_1 = BpTestWallet::with_descriptor(&wlt_desc);
    let mut wlt_2 = BpTestWallet::with_descriptor(&wlt_desc);

    let utxo = wlt_1.get_utxo(None);

    let amt_1 = 200;
    let contract_id_1 = wlt_1.issue_nia(amt_1, Some(&utxo));

    let amt_2 = 100;
    let contract_id_2 = wlt_1.issue_nia(amt_2, Some(&utxo));

    let amt_chg = 50;
    let coloring_info = ColoringInfo {
        asset_info_map: HashMap::from([
            (
                contract_id_1,
                AssetColoringInfo {
                    input_outpoints: vec![utxo],
                    assignments: vec![AssetAssignment {
                        destination: wlt_2.get_secret_seal(None, None).into(),
                        amount: amt_1 - amt_chg,
                    }],
                },
            ),
            (
                contract_id_2,
                AssetColoringInfo {
                    input_outpoints: vec![utxo],
                    assignments: vec![AssetAssignment {
                        destination: wlt_2.get_secret_seal(None, None).into(),
                        amount: amt_2 - amt_chg,
                    }],
                },
            ),
        ]),
        static_blinding: None,
        nonce: None,
        close_method: wlt_1.close_method(),
    };
    let (consignments, tx, _, tweak_info) = wlt_1.pay_full_flexible(coloring_info, None, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    for consignment in consignments.into_values() {
        wlt_2.accept_transfer(consignment.clone(), None);
    }
    if let Some((witness_info, tapret_commitment)) = tweak_info {
        wlt_2.add_tapret_tweak(witness_info.terminal(), tapret_commitment);
    }
    wlt_2.sync();
    wlt_1.sync();

    wlt_1.check_allocations(contract_id_1, AssetSchema::Nia, vec![amt_chg], false);
    wlt_1.check_allocations(contract_id_2, AssetSchema::Nia, vec![amt_chg], false);

    wlt_2.check_allocations(
        contract_id_1,
        AssetSchema::Nia,
        vec![amt_1 - amt_chg],
        false,
    );
    wlt_2.check_allocations(
        contract_id_2,
        AssetSchema::Nia,
        vec![amt_2 - amt_chg],
        false,
    );
    wlt_2.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id_1,
        amt_1 - amt_chg - 1,
        0,
        None,
    );
    wlt_2.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id_2,
        amt_2 - amt_chg - 1,
        0,
        None,
    );
}

#[rstest]
fn extra_after_merge() {
    initialize();

    let wlt_desc = DescriptorType::Wpkh;
    let mut wlt_1 = BpTestWallet::with_descriptor(&wlt_desc);
    let mut wlt_2 = BpTestWallet::with_descriptor(&wlt_desc);

    let utxo_1 = wlt_1.get_utxo(None);
    let utxo_2 = wlt_1.get_utxo(None);

    let amt_1 = 100;
    let amt_2 = 200;

    let contract_id = wlt_1.issue_with_info(
        AssetInfo::default_nia(vec![amt_1, amt_2]),
        vec![Some(utxo_1), Some(utxo_2)],
        None,
        None,
    );
    let asset_schema = wlt_1.asset_schema(contract_id);
    let schema_id = wlt_1.schema_id(contract_id);
    let contract = wlt_1.stock().contract_data(contract_id).unwrap();
    let assignment_type = contract
        .rules
        .schema()
        .assignment_types_for_state(asset_schema.default_state_type())[0];
    let transition_type = contract
        .rules
        .schema()
        .default_transition_for_assignment(assignment_type);

    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt_2,
        InvoiceType::Blinded(Some(utxo_1)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice.clone(), None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer(consignment, None);
    wlt_1.sync();

    // retrieve the two opouts on utxo
    let mut allocations = wlt_1
        .contract_assignments_for(contract_id, vec![utxo_1])
        .into_values()
        .flat_map(|v| v.into_iter())
        .collect::<Vec<_>>();
    allocations.sort_by(|(_, a1), (_, a2)| a1.cmp(a2));
    assert_eq!(allocations.len(), 2);
    let (opout_1, _) = allocations[0];
    let (opout_2, _) = allocations[1];

    let btc_change = wlt_1.get_address();
    let (mut psbt, _) = wlt_1.construct_psbt(vec![utxo_1], vec![(btc_change, None)], None);
    psbt.construct_output_expect(ScriptPubkey::op_return(&[]), Sats::ZERO);
    psbt.output_mut(1).unwrap().set_opret_host();
    psbt.set_rgb_close_method(CloseMethod::OpretFirst);
    // 1st transition
    let mut transition_builder = wlt_1
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let state = asset_schema.allocated_state(amt_1);
    transition_builder = transition_builder
        .add_input(opout_1, state.clone())
        .unwrap();
    let secret_seal = wlt_2.get_secret_seal(None, None);
    let seal_1 = BuilderSeal::Concealed(secret_seal);
    transition_builder = transition_builder
        .add_owned_state_raw(*assignment_type, seal_1, state)
        .unwrap();
    let transition = transition_builder.complete_transition().unwrap();
    psbt.push_rgb_transition(transition).unwrap();
    // 2nd transition
    let mut transition_builder = wlt_1
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let state = asset_schema.allocated_state(amt_2);
    transition_builder = transition_builder
        .add_input(opout_2, state.clone())
        .unwrap();
    let secret_seal_extra = wlt_1.get_secret_seal(None, None);
    let seal_2 = BuilderSeal::Concealed(secret_seal_extra);
    transition_builder = transition_builder
        .add_owned_state_raw(*assignment_type, seal_2, state)
        .unwrap();
    let transition = transition_builder.complete_transition().unwrap();
    psbt.push_rgb_transition(transition).unwrap();
    psbt.set_as_unmodifiable();
    let fascia = psbt.rgb_commit().unwrap();
    let witness_id = psbt.txid();
    let tx = wlt_1.sign_finalize_extract(&mut psbt);
    wlt_1.broadcast_tx(&tx);
    wlt_2.sync();

    let mut beneficiaries = AssetBeneficiariesMap::new();
    beneficiaries.insert(contract_id, vec![seal_1]);
    let consignment = wlt_1
        .create_consignments(beneficiaries, witness_id, &fascia, None)
        .into_values()
        .next()
        .unwrap();
    wlt_1.consume_fascia(fascia, witness_id);
    wlt_2.accept_transfer(consignment, None);
}

#[rstest]
fn contract_linking() {
    initialize();

    let wlt_desc = DescriptorType::Wpkh;
    let mut wlt_1 = BpTestWallet::with_descriptor(&wlt_desc);
    let mut wlt_2 = BpTestWallet::with_descriptor(&wlt_desc);

    let issuance_utxo_1 = wlt_1.get_utxo(None);
    let amt_1 = 100;
    let mut asset_info_1 = AssetInfo::default_ifa(vec![amt_1], vec![]);
    if let AssetInfo::Ifa {
        ref mut link_info, ..
    } = asset_info_1
    {
        *link_info = (None, Some(issuance_utxo_1));
    }
    let contract_id_1 =
        wlt_1.issue_with_info(asset_info_1, vec![Some(issuance_utxo_1)], None, None);

    let mint_right_utxo = wlt_1.get_utxo(None);
    let bfa_link_utxo = wlt_1.get_utxo(None);
    let mut asset_info_2 = AssetInfo::bfa(
        Some("BFATCKR"),
        "BFA asset name",
        2,
        None,
        "BFA terms",
        None,
        BridgeLocation::Evm(EvmContract {
            chain_id: 1,
            address: EvmAddress::default(),
        }),
        None,
        vec![mint_right_utxo],
    );
    if let AssetInfo::Bfa {
        ref mut link_info, ..
    } = asset_info_2
    {
        *link_info = (Some(contract_id_1), Some(bfa_link_utxo));
    }
    let contract_id_2 = wlt_1.issue_with_info(asset_info_2, vec![], None, None);

    let issuance_utxo_3 = wlt_1.get_utxo(None);
    let amt_3 = 200;
    let mut asset_info_3 = AssetInfo::default_ifa(vec![amt_3], vec![]);
    if let AssetInfo::Ifa {
        ref mut link_info, ..
    } = asset_info_3
    {
        *link_info = (Some(contract_id_2), None);
    }
    let contract_id_3 =
        wlt_1.issue_with_info(asset_info_3, vec![Some(issuance_utxo_3)], None, None);

    // sending contract_id_1 allocation causes link right to be moved in extra
    let schema_id_1 = wlt_1.schema_id(contract_id_1);
    let invoice = wlt_2.invoice(
        contract_id_1,
        schema_id_1,
        amt_1,
        InvoiceType::Blinded(None),
    );
    let (consignment, tx, _, psbt_meta) = wlt_1.pay_full(invoice, None, None, true, None);
    let txid = txid_bp_to_bitcoin(tx.txid());
    wlt_1.mine_tx(&txid, false);
    wlt_2.accept_transfer(consignment, None);
    wlt_1.sync();

    // LINK C1 -> C2
    let link_utxo = Outpoint::new(txid, psbt_meta.change_vout.unwrap());
    let (link_consignment_1, _) = wlt_1.link_contract(contract_id_1, contract_id_2, link_utxo);

    // give wlt_2 knowledge of BFA schema
    let mint_amt = 1000;
    wlt_1.mint_bfa(contract_id_2, mint_amt, 20_000_000);
    wlt_1.send_bfa(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id_2,
        mint_amt / 2,
        2000,
    );

    // transfer the BFA link right before the link transition spends it
    let bfa_link_dest = wlt_1.get_utxo(None);
    let schema_id_2 = wlt_1.schema_id(contract_id_2);
    let invoice = wlt_1.invoice_void(
        contract_id_2,
        schema_id_2,
        fname!("linkRight"),
        InvoiceType::Blinded(Some(bfa_link_dest)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer_bfa(consignment, |_claim| true);
    wlt_1.sync();

    // LINK C2 -> C3
    let (link_consignment_2, _) = wlt_1.link_contract(contract_id_2, contract_id_3, bfa_link_dest);
    wlt_1.send_ifa(&mut wlt_2, InvoiceType::Blinded(None), contract_id_3, amt_3);

    assert_eq!(
        contract_id_1,
        wlt_2
            .contract_wrapper::<BridgedFungibleAsset>(contract_id_2)
            .link_from()
            .unwrap()
            .unwrap()
    );
    assert_eq!(
        contract_id_2,
        wlt_2
            .contract_wrapper::<InflatableFungibleAsset>(contract_id_3)
            .link_from()
            .unwrap()
            .unwrap()
    );
    assert!(
        wlt_2
            .contract_wrapper::<InflatableFungibleAsset>(contract_id_1)
            .link_to()
            .unwrap()
            .is_none()
    );
    assert!(
        wlt_2
            .contract_wrapper::<BridgedFungibleAsset>(contract_id_2)
            .link_to()
            .unwrap()
            .is_none()
    );

    let validate_link_1_2 = |wlt: &BpTestWallet| {
        wlt.wallet
            .stock()
            .validate_contracts_link::<InflatableFungibleAsset, BridgedFungibleAsset>(
                contract_id_1,
                contract_id_2,
            )
    };
    let validate_link_2_3 = |wlt: &BpTestWallet| {
        wlt.wallet
            .stock()
            .validate_contracts_link::<BridgedFungibleAsset, InflatableFungibleAsset>(
                contract_id_2,
                contract_id_3,
            )
    };

    validate_link_1_2(&wlt_2).unwrap_err();
    validate_link_2_3(&wlt_2).unwrap_err();
    wlt_2.accept_transfer(link_consignment_1, None);
    validate_link_1_2(&wlt_2).unwrap();
    validate_link_2_3(&wlt_2).unwrap_err();
    wlt_2.accept_transfer_bfa(link_consignment_2, |_claim| true);
    validate_link_2_3(&wlt_2).unwrap();
}

#[test]
fn spv_proofs() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_supply = 600;
    let contract_id = wlt_1.issue_nia(issued_supply, None);
    let schema_id = wlt_1.schema_id(contract_id);

    // 1st transfer: wlt_1 -> wlt_2, gets mined
    let (_, tx_1) = wlt_1.send(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        400,
        1000,
        None,
    );
    let witness_1 = txid_bp_to_bitcoin(tx_1.txid());

    // wlt_2 holds the SPV proof of the witness it knows
    let resolver = wlt_2.get_resolver();
    wlt_2.store_spv_proof(witness_1, &resolver);

    // 2nd transfer: wlt_2 -> wlt_1. Its consignment carries the SPV proof of the 1st
    // witness; the 2nd witness has just been created, so it has no proof yet.
    let invoice = wlt_1.invoice(contract_id, schema_id, 200, InvoiceType::Blinded(None));
    let (consignment, tx_2, _, _) = wlt_2.pay_full(invoice, Some(1000), None, true, None);
    let witness_2 = txid_bp_to_bitcoin(tx_2.txid());
    wlt_2.mine_tx(&witness_2, false);

    let proofs: HashMap<Txid, Option<SpvProof>> = consignment
        .bundles
        .iter()
        .map(|wb| (wb.witness_id(), wb.spv_proof.clone()))
        .collect();
    assert_eq!(proofs.len(), 2);
    assert!(proofs[&witness_1].is_some());
    assert!(proofs[&witness_2].is_none());

    // wlt_1 validates and accepts with a resolver which cannot resolve the 1st witness:
    // both steps have to go through its SPV proof
    let fallback = wlt_1.get_resolver();
    let spv_resolver = SpvOnlyResolver::with(&fallback, [witness_1]);
    wlt_1.accept_transfer_custom(consignment.clone(), None, &spv_resolver);
    wlt_1.check_allocations(
        contract_id,
        AssetSchema::Nia,
        vec![issued_supply - 400, 200],
        false,
    );

    // a tampered SPV proof is detected: moving the TX one position to the right in the
    // block makes the merkle root recomputation fail. It buys the sender nothing, since
    // the witness is then resolved as if no proof had been supplied, which this SPV-only
    // resolver cannot do
    let mut tampered = consignment.clone();
    let mut bundles = tampered.bundles.release();
    let bundle = bundles
        .iter_mut()
        .find(|wb| wb.witness_id() == witness_1)
        .unwrap();
    bundle.spv_proof.as_mut().unwrap().pos += 1;
    tampered.bundles = LargeVec::from_checked(bundles);
    let res = tampered
        .validate(
            &AssetSchema::Nia.schema_rules(),
            &spv_resolver,
            &ValidationConfig {
                chain_net: wlt_1.chain_net(),
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(
        matches!(res, ValidationError::InvalidConsignment(Failure::SealNoPubWitness(_, txid)) if txid == witness_1),
        "unexpected validation error: {res:?}"
    );
}

/// A proof the receiver has already vetted survives a consignment it cannot check.
///
/// Consuming a consignment re-checks the proofs it carries, and one which fails to verify
/// must not reach the store. A resolver with no access to block headers verifies none of
/// them, which is a statement about the resolver and not about the proofs: the receiver's
/// own proof for that witness, checked when it was stored, must be left alone. Dropping it
/// would strip the proofs exactly from the clients which have no indexer to fall back on,
/// and which resolve their witnesses from those proofs. Only a refutation, which needs the
/// header this resolver cannot fetch, takes a stored proof back out - see
/// `stale_spv_proof_is_refreshed_and_tolerated`.
#[test]
fn unverifiable_proof_does_not_drop_the_stored_one() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(600, None);
    let schema_id = wlt_1.schema_id(contract_id);

    // 1st transfer, mined: both wallets end up holding the same verified proof for it
    let (_, tx_1) = wlt_1.send(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        400,
        1000,
        None,
    );
    let witness_1 = txid_bp_to_bitcoin(tx_1.txid());
    let resolver = wlt_2.get_resolver();
    let proof = wlt_2.store_spv_proof(witness_1, &resolver);
    wlt_1.sync_and_update_witnesses(None);
    let wlt_1_resolver = wlt_1.get_resolver();
    assert_eq!(wlt_1.store_spv_proof(witness_1, &wlt_1_resolver), proof);

    // 2nd transfer, back to wlt_2: its consignment carries the 1st witness with the very
    // proof wlt_2 already holds for it
    let invoice = wlt_2.invoice(contract_id, schema_id, 100, InvoiceType::Blinded(None));
    let (consignment, tx_2, _, _) = wlt_1.pay_full(invoice, Some(1000), None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx_2.txid()), false);
    assert!(
        consignment
            .bundles
            .iter()
            .any(|wb| wb.witness_id() == witness_1 && wb.spv_proof.as_ref() == Some(&proof))
    );

    // wlt_2 accepts it with a resolver which cannot serve block headers
    let no_headers = NoHeadersResolver::with(&resolver);
    wlt_2.accept_transfer_custom(consignment, None, &no_headers);

    // the proof it vetted when storing it is still there
    assert_eq!(
        wlt_2
            .stock()
            .as_store()
            .witness(witness_1)
            .unwrap()
            .unwrap()
            .spv_proof
            .as_ref(),
        Some(&proof)
    );
    wlt_2.check_allocations(contract_id, schema_id, vec![400, 100], false);
}

/// A reorg moving a witness to another block invalidates the SPV proof stored for it.
///
/// Witness resolution has to notice and fall back to retrieving the TX, picking up the new
/// position. Reporting the witness as unresolved instead would archive it and invalidate
/// its operations, even though it is perfectly valid at a different height.
#[test]
#[serial]
fn reorg_with_spv_proofs() {
    initialize();
    connect_reorg_nodes();

    let mut wlt_1 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);
    let mut wlt_2 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);

    let contract_id = wlt_1.issue_nia(600, None);
    let schema_id = wlt_1.schema_id(contract_id);

    let utxo = wlt_2.get_utxo(None);
    mine_custom(false, INSTANCE_2, 6);
    disconnect_reorg_nodes();

    // the transfer is mined on the first node
    let amt = 400;
    let invoice = wlt_2.invoice(
        contract_id,
        schema_id,
        amt,
        InvoiceType::Blinded(Some(utxo)),
    );
    let (_, tx) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);
    let witness = txid_bp_to_bitcoin(tx.txid());

    // wlt_2 stores the SPV proof of the witness as mined on that node
    let resolver = wlt_2.get_resolver();
    let stored_proof = wlt_2.store_spv_proof(witness, &resolver);

    // the second node, which never saw that block, mines the same TX at another height
    mine_custom(false, INSTANCE_3, 3);
    broadcast_tx_and_mine(&tx, INSTANCE_3);

    // the stored proof is now stale: the block the second node has at that height is not
    // the one the proof was built from, so its merkle root is not reproduced. Asserted so
    // that the fallback below is not vacuous.
    let new_resolver = get_resolver(&indexer_url(INSTANCE_3, Network::Regtest));
    let header = new_resolver
        .get_block_header(stored_proof.block_height)
        .unwrap();
    assert!(stored_proof.validate(witness, &header).is_err());

    // switching to the second node re-resolves every witness: the stale proof must not
    // cost wlt_2 its allocation
    wlt_2.switch_to_instance(INSTANCE_3);
    wlt_2.check_allocations(contract_id, schema_id, vec![amt], false);
    assert!(matches!(
        wlt_2.get_witness_ord(&witness),
        WitnessOrd::Mined(_)
    ));
    // the refuted proof is dropped, so that the consignments composed from now on do not
    // keep shipping it and retrieving a proof again picks up the one for the new block
    assert!(
        wlt_2
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .is_none()
    );
    let refreshed = wlt_2.store_spv_proof(witness, &new_resolver);
    assert_ne!(refreshed, stored_proof);
}

/// An SPV proof invalidated by a reorg must not cost the wallet every later transfer.
///
/// Two things have to hold for that: updating the witnesses has to drop the stale proof, so
/// that retrieving proofs again replaces it instead of skipping the witness for already
/// having one, and a receiver has to tolerate a stale proof which slipped into a
/// consignment before the reorg was noticed.
///
/// Whether the receiver ends up storing the stale proof it was handed depends on what it
/// already had, covered by `receiver_stores_proofs`: a proof of its own is kept over the
/// incoming one, and with nothing of its own it stores no refuted proof either.
///
/// `reorg_with_spv_proofs` shows a reorg leaves the wallet holding a proof which no longer
/// validates; this starts from that state, reproduced deterministically by storing a proof
/// pointing at a block which is not the one at its height.
#[rstest]
#[case(true)]
#[case(false)]
fn stale_spv_proof_is_refreshed_and_tolerated(#[case] receiver_stores_proofs: bool) {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(600, None);
    let schema_id = wlt_1.schema_id(contract_id);

    let (_, tx) = wlt_1.send(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        400,
        1000,
        None,
    );
    let witness = txid_bp_to_bitcoin(tx.txid());

    let resolver = wlt_2.get_resolver();
    let proof = wlt_2.store_spv_proof(witness, &resolver);

    // the state a reorg leaves behind: the block now at the proof's height is not the one
    // the proof was built from, reproduced here by pointing the proof at another height
    let stale = SpvProof {
        block_height: NonZeroU32::new(proof.block_height.get() - 1).unwrap(),
        ..proof.clone()
    };
    assert!(
        stale
            .validate(
                witness,
                &resolver.get_block_header(stale.block_height).unwrap()
            )
            .is_err()
    );
    wlt_2
        .stock_mut()
        .store_spv_proof(witness, stale.clone())
        .unwrap();

    // a stored proof is taken at face value while it stands: nothing re-checks it against
    // the chain, so it stays until the witnesses are updated
    assert_eq!(
        wlt_2
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .as_ref(),
        Some(&stale)
    );

    // updating the witnesses is what reconciles the store with the chain: it finds the
    // proof refuted and drops it
    wlt_2.update_witnesses(1, vec![]);
    assert!(
        wlt_2
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .is_none()
    );

    // with the stale proof gone, retrieving a proof again repairs the witness
    assert_eq!(wlt_2.store_spv_proof(witness, &resolver), proof);

    // a reorg between storing a proof and building a consignment leaves no chance to
    // refresh it, so a stale proof can still reach the receiver
    wlt_2
        .stock_mut()
        .store_spv_proof(witness, stale.clone())
        .unwrap();
    wlt_1.sync_and_update_witnesses(None);
    let wlt_1_resolver = wlt_1.get_resolver();
    // with a proof of its own for that same witness, the receiver has two disagreeing
    // proofs to reconcile when consuming the consignment; with none, it has to decide
    // whether to store the one it is handed
    if receiver_stores_proofs {
        assert_eq!(wlt_1.store_spv_proof(witness, &wlt_1_resolver), proof);
    }
    assert_eq!(
        wlt_1
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .as_ref(),
        receiver_stores_proofs.then_some(&proof)
    );
    let invoice = wlt_1.invoice(contract_id, schema_id, 100, InvoiceType::Blinded(None));
    let Beneficiary::BlindedSeal(secret_seal) = invoice.beneficiary.into_inner() else {
        unreachable!("blinded invoice")
    };
    let (consignment, tx_2, _, _) = wlt_2.pay_full(invoice, Some(1000), None, true, None);
    wlt_2.mine_tx(&txid_bp_to_bitcoin(tx_2.txid()), false);
    assert!(
        consignment
            .bundles
            .iter()
            .any(|wb| wb.witness_id() == witness && wb.spv_proof.as_ref() == Some(&stale))
    );
    // the proof in the store is the one which travels even when the transfer is composed
    // with a resolver: it is shipped as is, without being checked against the chain
    let with_resolver =
        wlt_2.consign_transfer(contract_id, [], [secret_seal], [], None, Some(&resolver));
    assert!(
        with_resolver
            .bundles
            .iter()
            .any(|wb| wb.witness_id() == witness && wb.spv_proof.as_ref() == Some(&stale))
    );

    // the receiver accepts it all the same: the witness is resolved as if it carried no
    // proof, which is legal anyway, and the stale proof is reported as a warning
    let validated = consignment
        .validate(
            &AssetSchema::Nia.schema_rules(),
            &wlt_1.get_resolver(),
            &ValidationConfig {
                chain_net: wlt_1.chain_net(),
                ..Default::default()
            },
        )
        .unwrap();
    let status = validated.clone().into_validation_status();
    assert_eq!(status.validity(), Validity::Warnings);
    assert!(
        status
            .warnings
            .iter()
            .any(|w| matches!(w, Warning::InvalidSpvProof(_, txid) if *txid == witness)),
        "unexpected warnings: {:?}",
        status.warnings
    );

    // consuming it does not fail on the disagreement, and the stale proof neither overwrites
    // the proof the receiver already had nor becomes the one it stores for that witness
    wlt_1
        .stock_mut()
        .accept_transfer(validated, &wlt_1_resolver)
        .unwrap();
    assert_eq!(
        wlt_1
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .as_ref(),
        receiver_stores_proofs.then_some(&proof)
    );
    wlt_1.check_allocations(contract_id, schema_id, vec![200, 100], false);
}

/// A wallet which keeps no SPV proof in its store can still hand its counterparty a
/// consignment carrying them, by passing a resolver when composing the transfer.
///
/// The witness of the transfer being composed is the exception: the consignment is handed
/// over before that TX is broadcast, so there is nothing to prove yet.
#[test]
fn spv_proofs_retrieved_while_composing_the_transfer() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(600, None);
    let schema_id = wlt_1.schema_id(contract_id);

    // 1st transfer, mined: the only witness which can carry a proof
    let invoice = wlt_2.invoice(contract_id, schema_id, 400, InvoiceType::Blinded(None));
    let (_, tx_1) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);
    let witness_1 = txid_bp_to_bitcoin(tx_1.txid());

    // 2nd transfer, left unmined, as it would be when the consignment is handed over
    let invoice = wlt_1.invoice(contract_id, schema_id, 100, InvoiceType::Blinded(None));
    let Beneficiary::BlindedSeal(secret_seal) = invoice.beneficiary.into_inner() else {
        unreachable!("blinded invoice")
    };
    let (consignment, tx_2, _, _) = wlt_2.pay_full(invoice, Some(1000), None, true, None);
    let witness_2 = txid_bp_to_bitcoin(tx_2.txid());

    // wlt_2 never stored a proof, so composing without a resolver carries none
    assert!(consignment.bundles.iter().all(|wb| wb.spv_proof.is_none()));

    // an indexer whose backend cannot produce inclusion proofs opts out with an empty
    // impl. Retrieval being best-effort, composing through it carries no proof either,
    // instead of failing the transfer over a capability the sender never asked about
    struct NoSpvIndexer;
    impl ResolveSpvProof for NoSpvIndexer {}
    impl ResolveWitness for NoSpvIndexer {
        fn resolve_witness(&self, _: Txid) -> Result<WitnessStatus, WitnessResolverError> {
            Ok(WitnessStatus::Unresolved)
        }
        fn check_chain_net(&self, _: ChainNet) -> Result<(), WitnessResolverError> {
            Ok(())
        }
    }
    let consignment = wlt_2.consign_transfer(
        contract_id,
        [],
        [secret_seal],
        [],
        None,
        Some(&NoSpvIndexer),
    );
    assert!(consignment.bundles.iter().all(|wb| wb.spv_proof.is_none()));

    // composing the same transfer with one retrieves the proofs missing from the store
    let resolver = wlt_2.get_resolver();
    let consignment =
        wlt_2.consign_transfer(contract_id, [], [secret_seal], [], None, Some(&resolver));
    let proofs: HashMap<Txid, Option<SpvProof>> = consignment
        .bundles
        .iter()
        .map(|wb| (wb.witness_id(), wb.spv_proof.clone()))
        .collect();
    assert_eq!(proofs.len(), 2);
    assert!(proofs[&witness_1].is_some());
    assert!(
        proofs[&witness_2].is_none(),
        "an unmined witness has no proof to carry"
    );

    // retrieval is per consignment: the store is left alone
    assert!(
        wlt_2
            .stock()
            .as_store()
            .witness(witness_1)
            .unwrap()
            .unwrap()
            .spv_proof
            .is_none()
    );

    // a wallet which does want them kept stores exactly what composing retrieved,
    // without the resolver being asked again
    let (consignment, stored) = wlt_2.consign_transfer_storing_proofs(
        contract_id,
        [],
        [secret_seal],
        [],
        None,
        Some(&resolver),
    );
    assert_eq!(stored, 1, "only the mined witness had a proof to retrieve");
    let kept = wlt_2
        .stock()
        .as_store()
        .witness(witness_1)
        .unwrap()
        .unwrap()
        .spv_proof;
    assert_eq!(kept.as_ref(), proofs[&witness_1].as_ref());

    // composing again now retrieves nothing: the proof comes out of the store, so
    // there is nothing left to hand back or store
    let (_, stored) = wlt_2.consign_transfer_storing_proofs(
        contract_id,
        [],
        [secret_seal],
        [],
        None,
        Some(&resolver),
    );
    assert_eq!(
        stored, 0,
        "a proof already in the store is not retrieved again"
    );

    // and now the proof travels without any resolver at all, which is what the
    // storing bought: composing with `None` carries what the store holds
    let consignment_from_store =
        wlt_2.consign_transfer(contract_id, [], [secret_seal], [], None, None);
    assert!(
        consignment_from_store
            .bundles
            .iter()
            .any(|wb| wb.witness_id() == witness_1 && wb.spv_proof == kept),
        "the stored proof must be carried without a resolver"
    );

    // the retrieved proof is what lets wlt_1 accept without resolving the 1st witness
    let fallback = wlt_1.get_resolver();
    let spv_resolver = SpvOnlyResolver::with(&fallback, [witness_1]);
    wlt_1.accept_transfer_custom(consignment, None, &spv_resolver);
    wlt_1.check_allocations(contract_id, AssetSchema::Nia, vec![200, 100], false);
}

/// A proof arriving in a consignment is stored only if it could be checked here.
///
/// A resolver which serves no block headers cannot check one, and neither can any later
/// [`Stock::update_witnesses`] through that same resolver, so storing it would leave the
/// store with a proof nothing ever vetted and shipping it to every later counterparty.
/// Whether the proof is any good is beside the point: it is dropped for not having been
/// checked, which is why the one used here is perfectly valid.
#[rstest]
#[case(true)]
#[case(false)]
fn unvetted_spv_proof_is_not_stored(#[case] resolver_serves_headers: bool) {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(600, None);
    let schema_id = wlt_1.schema_id(contract_id);

    // wlt_1 -> wlt_2, mined, so that its witness can carry a proof
    let (_, tx) = wlt_1.send(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        400,
        1000,
        None,
    );
    let witness = txid_bp_to_bitcoin(tx.txid());

    // wlt_2 -> wlt_1, its consignment carrying the valid proof of the 1st witness
    let wlt_2_resolver = wlt_2.get_resolver();
    wlt_2.store_spv_proof(witness, &wlt_2_resolver);
    let invoice = wlt_1.invoice(contract_id, schema_id, 100, InvoiceType::Blinded(None));
    let (consignment, tx_2, _, _) = wlt_2.pay_full(invoice, Some(1000), None, true, None);
    wlt_2.mine_tx(&txid_bp_to_bitcoin(tx_2.txid()), false);
    let carried = consignment
        .bundles
        .iter()
        .find(|wb| wb.witness_id() == witness)
        .and_then(|wb| wb.spv_proof.clone())
        .expect("the mined witness travels with its proof");

    // a resolver which resolves witnesses as usual but serves no block headers, leaving
    // `get_block_header` at its `NotSupported` default
    struct HeaderlessResolver<'a>(&'a AnyResolver);
    impl ResolveWitness for HeaderlessResolver<'_> {
        fn resolve_witness(&self, witness_id: Txid) -> Result<WitnessStatus, WitnessResolverError> {
            self.0.resolve_witness(witness_id)
        }
        fn check_chain_net(&self, chain_net: ChainNet) -> Result<(), WitnessResolverError> {
            self.0.check_chain_net(chain_net)
        }
    }

    // the accept succeeds either way: an unverifiable proof is no reason to refuse a
    // consignment, the witness is simply resolved the regular way
    let fallback = wlt_1.get_resolver();
    if resolver_serves_headers {
        wlt_1.accept_transfer_custom(consignment, None, &fallback);
    } else {
        wlt_1.accept_transfer_custom(consignment, None, &HeaderlessResolver(&fallback));
    }
    wlt_1.check_allocations(contract_id, schema_id, vec![200, 100], false);

    // the proof is kept only where it could be checked
    assert_eq!(
        wlt_1
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .as_ref(),
        resolver_serves_headers.then_some(&carried)
    );
}

/// Wallets which have sent a mined witness and hold an SPV proof for it pointing beyond the
/// tip, as a bogus proof would: the 1st wallet, the 2nd one (the holder), the contract and
/// the witness, with the proof.
fn setup_spv_proof_beyond_tip() -> (BpTestWallet, BpTestWallet, ContractId, Txid, SpvProof) {
    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(600, None);

    let (_, tx) = wlt_1.send(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        400,
        1000,
        None,
    );
    let witness = txid_bp_to_bitcoin(tx.txid());

    // the regtest chain keeps growing while tests run, so the proof points far beyond the tip
    let resolver = wlt_2.get_resolver();
    let beyond_tip = SpvProof {
        block_height: NonZeroU32::MAX,
        ..resolver.resolve_spv_proof(witness).unwrap()
    };
    wlt_2
        .stock_mut()
        .store_spv_proof(witness, beyond_tip.clone())
        .unwrap();
    wlt_1.sync_and_update_witnesses(None);

    (wlt_1, wlt_2, contract_id, witness, beyond_tip)
}

/// An SPV proof pointing beyond the tip, for a witness mined at another height, is wrong for
/// this chain: it is treated as a proof failing to verify, reported as invalid by validation
/// and dropped by the stock.
#[test]
fn spv_proof_beyond_tip_is_refuted() {
    initialize();

    let (mut wlt_1, mut wlt_2, contract_id, witness, beyond_tip) = setup_spv_proof_beyond_tip();
    let schema_id = wlt_1.schema_id(contract_id);

    // every indexer reports a height with no block as such, not as a failure to fetch its
    // header
    let mut resolvers = vec![wlt_2.get_resolver()];
    // the bitcoind RPC is only exposed under the electrum profile
    if *INDEXER.get().unwrap() == Indexer::Electrum {
        resolvers.push(wlt_2.get_bitcoind_resolver());
    }
    for resolver in &resolvers {
        assert_eq!(
            resolver.get_block_header(beyond_tip.block_height),
            Err(WitnessResolverError::NoBlockAtHeight(
                beyond_tip.block_height
            ))
        );
    }

    // a consignment carrying it is accepted, the proof being reported as invalid
    let invoice = wlt_1.invoice(contract_id, schema_id, 100, InvoiceType::Blinded(None));
    let (consignment, tx_2, _, _) = wlt_2.pay_full(invoice, Some(1000), None, true, None);
    wlt_2.mine_tx(&txid_bp_to_bitcoin(tx_2.txid()), false);
    assert!(
        consignment
            .bundles
            .iter()
            .any(|wb| wb.witness_id() == witness && wb.spv_proof.as_ref() == Some(&beyond_tip))
    );
    let wlt_1_resolver = wlt_1.get_resolver();
    let validated = consignment
        .validate(
            &AssetSchema::Nia.schema_rules(),
            &wlt_1_resolver,
            &ValidationConfig {
                chain_net: wlt_1.chain_net(),
                ..Default::default()
            },
        )
        .unwrap();
    let status = validated.clone().into_validation_status();
    assert_eq!(status.validity(), Validity::Warnings);
    assert!(
        status
            .warnings
            .iter()
            .any(|w| matches!(w, Warning::InvalidSpvProof(_, txid) if *txid == witness)),
        "unexpected warnings: {:?}",
        status.warnings
    );

    // the receiver doesn't store it
    wlt_1
        .stock_mut()
        .accept_transfer(validated, &wlt_1_resolver)
        .unwrap();
    assert!(
        wlt_1
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .is_none()
    );
    assert!(matches!(
        wlt_1.stock().as_store().witness_ord(witness).unwrap(),
        Some(WitnessOrd::Mined(_))
    ));
    wlt_1.check_allocations(contract_id, schema_id, vec![200, 100], false);

    // the holder drops it when updating the witnesses, which stay mined
    wlt_2.sync_and_update_witnesses(None);
    assert!(
        wlt_2
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .is_none()
    );
    assert!(matches!(
        wlt_2.stock().as_store().witness_ord(witness).unwrap(),
        Some(WitnessOrd::Mined(_))
    ));
    wlt_2.check_allocations(contract_id, schema_id, vec![300], false);
}

/// Resolver behind the chain an SPV proof was built on, not knowing `witness` (`ord` is `None`)
/// or seeing it as `ord`.
struct BehindResolver<'a> {
    witness: Txid,
    ord: Option<WitnessOrd>,
    fallback: &'a AnyResolver,
}

impl ResolveWitness for BehindResolver<'_> {
    fn resolve_witness(&self, witness_id: Txid) -> Result<WitnessStatus, WitnessResolverError> {
        let status = self.fallback.resolve_witness(witness_id)?;
        if witness_id != self.witness {
            return Ok(status);
        }
        Ok(match (status, self.ord) {
            (WitnessStatus::Resolved(tx, _), Some(ord)) => WitnessStatus::Resolved(tx, ord),
            _ => WitnessStatus::Unresolved,
        })
    }
    fn get_block_header(&self, height: NonZeroU32) -> Result<BlockHeader, WitnessResolverError> {
        self.fallback.get_block_header(height)
    }
    fn check_chain_net(&self, chain_net: ChainNet) -> Result<(), WitnessResolverError> {
        self.fallback.check_chain_net(chain_net)
    }
}

/// An SPV proof pointing beyond the tip, for a witness the resolver sees in the mempool, may
/// just come from a chain the resolver is behind: the proof is left unchecked and the witness
/// takes the ord the resolver sees, as with a resolver serving no headers. The receiver doesn't
/// store the proof, while the holder keeps it.
#[test]
fn spv_proof_beyond_tip_of_mempool_witness_is_unchecked() {
    initialize();

    let (mut wlt_1, mut wlt_2, contract_id, witness, beyond_tip) = setup_spv_proof_beyond_tip();
    let schema_id = wlt_1.schema_id(contract_id);

    let wlt_1_resolver = wlt_1.get_resolver();
    let wlt_1_behind = BehindResolver {
        witness,
        ord: Some(WitnessOrd::Tentative),
        fallback: &wlt_1_resolver,
    };
    let wlt_2_resolver = wlt_2.get_resolver();
    let wlt_2_behind = BehindResolver {
        witness,
        ord: Some(WitnessOrd::Tentative),
        fallback: &wlt_2_resolver,
    };

    let invoice = wlt_1.invoice(contract_id, schema_id, 100, InvoiceType::Blinded(None));
    let (consignment, tx_2, _, _) = wlt_2.pay_full(invoice, Some(1000), None, true, None);
    wlt_2.mine_tx(&txid_bp_to_bitcoin(tx_2.txid()), false);
    assert!(
        consignment
            .bundles
            .iter()
            .any(|wb| wb.witness_id() == witness && wb.spv_proof.as_ref() == Some(&beyond_tip))
    );

    // validation succeeds without reporting the proof as invalid
    let validated = consignment
        .validate(
            &AssetSchema::Nia.schema_rules(),
            &wlt_1_behind,
            &ValidationConfig {
                chain_net: wlt_1.chain_net(),
                ..Default::default()
            },
        )
        .unwrap();
    let status = validated.clone().into_validation_status();
    assert!(
        !status
            .warnings
            .iter()
            .any(|w| matches!(w, Warning::InvalidSpvProof(..))),
        "unexpected warnings: {:?}",
        status.warnings
    );

    // the receiver accepts it, with the witness in the mempool, and doesn't store the proof
    wlt_1
        .stock_mut()
        .accept_transfer(validated, &wlt_1_behind)
        .unwrap();
    assert!(
        wlt_1
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .is_none()
    );
    assert_eq!(
        wlt_1.stock().as_store().witness_ord(witness).unwrap(),
        Some(WitnessOrd::Tentative)
    );

    // once the resolver catches up, the witness is mined
    let res = wlt_1
        .stock_mut()
        .update_witnesses(&wlt_1_resolver, 1, vec![])
        .unwrap();
    assert!(res.failed.is_empty(), "{res:?}");
    assert!(matches!(
        wlt_1.stock().as_store().witness_ord(witness).unwrap(),
        Some(WitnessOrd::Mined(_))
    ));
    wlt_1.check_allocations(contract_id, schema_id, vec![200, 100], false);

    // the holder's witness takes the ord the resolver sees, the holder keeping the proof
    let res = wlt_2
        .stock_mut()
        .update_witnesses(&wlt_2_behind, 1, vec![])
        .unwrap();
    assert!(res.failed.is_empty(), "{res:?}");
    assert_eq!(
        wlt_2.stock().as_store().witness_ord(witness).unwrap(),
        Some(WitnessOrd::Tentative)
    );
    assert_eq!(
        wlt_2
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .as_ref(),
        Some(&beyond_tip)
    );
}

/// An SPV proof pointing beyond the tip doesn't change how a witness the resolver doesn't know
/// is treated: the consignment is rejected and the holder's witness is left unresolved, as
/// without a proof, while the holder keeps the proof, which the resolver being behind doesn't
/// make bad.
#[test]
fn spv_proof_beyond_tip_of_unknown_witness_is_treated_as_without_it() {
    initialize();

    let (mut wlt_1, mut wlt_2, contract_id, witness, beyond_tip) = setup_spv_proof_beyond_tip();
    let schema_id = wlt_1.schema_id(contract_id);

    let wlt_1_resolver = wlt_1.get_resolver();
    let wlt_1_behind = BehindResolver {
        witness,
        ord: None,
        fallback: &wlt_1_resolver,
    };
    let wlt_2_resolver = wlt_2.get_resolver();
    let wlt_2_behind = BehindResolver {
        witness,
        ord: None,
        fallback: &wlt_2_resolver,
    };

    let invoice = wlt_1.invoice(contract_id, schema_id, 100, InvoiceType::Blinded(None));
    let (consignment, tx_2, _, _) = wlt_2.pay_full(invoice, Some(1000), None, true, None);
    wlt_2.mine_tx(&txid_bp_to_bitcoin(tx_2.txid()), false);
    assert!(
        consignment
            .bundles
            .iter()
            .any(|wb| wb.witness_id() == witness && wb.spv_proof.as_ref() == Some(&beyond_tip))
    );
    let validation_config = ValidationConfig {
        chain_net: wlt_1.chain_net(),
        ..Default::default()
    };

    // validation rejects the consignment, as the witness has no public transaction
    assert!(matches!(
        consignment
            .clone()
            .validate(
                &AssetSchema::Nia.schema_rules(),
                &wlt_1_behind,
                &validation_config
            )
            .unwrap_err(),
        ValidationError::InvalidConsignment(Failure::SealNoPubWitness(_, txid)) if txid == witness
    ));

    // so does accepting it, if the resolver falls behind after validation
    let validated = consignment
        .validate(
            &AssetSchema::Nia.schema_rules(),
            &wlt_1_resolver,
            &validation_config,
        )
        .unwrap();
    assert!(matches!(
        wlt_1
            .stock_mut()
            .accept_transfer(validated.clone(), &wlt_1_behind),
        Err(StockError::AbsentValidWitness)
    ));

    // once the resolver catches up, the same consignment is accepted
    wlt_1
        .stock_mut()
        .accept_transfer(validated, &wlt_1_resolver)
        .unwrap();
    wlt_1.check_allocations(contract_id, schema_id, vec![200, 100], false);

    // updating the witnesses of the holder leaves it unresolved too, keeping the proof
    let res = wlt_2
        .stock_mut()
        .update_witnesses(&wlt_2_behind, 1, vec![])
        .unwrap();
    assert!(res.failed.is_empty(), "{res:?}");
    assert_eq!(
        wlt_2.stock().as_store().witness_ord(witness).unwrap(),
        Some(WitnessOrd::Archived)
    );
    assert_eq!(
        wlt_2
            .stock()
            .as_store()
            .witness(witness)
            .unwrap()
            .unwrap()
            .spv_proof
            .as_ref(),
        Some(&beyond_tip)
    );
}

/// Transfer resolved entirely through Bitcoin Core, retrieving the witness TXs, with no
/// SPV proof involved: the behaviour predating SPV support.
#[test]
fn transfer_with_bitcoind_resolver() {
    initialize();

    // the bitcoind RPC is only exposed under the electrum profile
    if *INDEXER.get().unwrap() != Indexer::Electrum {
        return;
    }

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_supply = 600;
    let contract_id = wlt_1.issue_nia(issued_supply, None);
    let schema_id = wlt_1.schema_id(contract_id);

    let invoice = wlt_2.invoice(contract_id, schema_id, 400, InvoiceType::Blinded(None));
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, Some(1000), None, true, None);
    let witness = txid_bp_to_bitcoin(tx.txid());
    wlt_1.mine_tx(&witness, false);

    // nothing carries an SPV proof: resolution goes through full TX retrieval
    assert!(consignment.bundles.iter().all(|wb| wb.spv_proof.is_none()));

    // wlt_2 validates and accepts using Bitcoin Core as its only resolver
    let resolver = wlt_2.get_bitcoind_resolver();
    wlt_2.accept_transfer_custom(consignment, None, &resolver);
    wlt_2.check_allocations(contract_id, AssetSchema::Nia, vec![400], false);

    // the witness resolves to a mined TX, and an unknown one is reported as such rather
    // than as an error, since the node has a transaction index
    assert!(matches!(
        resolver.resolve_witness(witness).unwrap(),
        WitnessStatus::Resolved(_, WitnessOrd::Mined(_))
    ));
    let unknown: Txid = "0000000000000000000000000000000000000000000000000000000000000001"
        .parse()
        .unwrap();
    assert_eq!(
        resolver.resolve_witness(unknown).unwrap(),
        WitnessStatus::Unresolved
    );
}

/// A node without a transaction index can verify SPV proofs but cannot resolve witnesses.
///
/// Crucially it must report the latter as an error: Core answers a witness lookup with no
/// transaction index the same way it answers one for a TX which does not exist, and
/// taking that for [`WitnessStatus::Unresolved`] would archive a perfectly valid witness.
#[test]
fn bitcoind_no_txindex_is_spv_only() {
    initialize();

    // the bitcoind RPC is only exposed under the electrum profile
    if *INDEXER.get().unwrap() != Indexer::Electrum {
        return;
    }

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(600, None);
    let (_, tx) = wlt_1.send(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        400,
        1000,
        None,
    );
    let witness = txid_bp_to_bitcoin(tx.txid());

    let txindex_resolver = wlt_2.get_bitcoind_resolver();
    let no_txindex_resolver = get_bitcoind_no_txindex_resolver();

    // the witness is mined and its proof is retrievable from the indexed node
    let proof = txindex_resolver.resolve_spv_proof(witness).unwrap();

    // the node with no transaction index cannot resolve the very same witness, and says
    // so instead of reporting it as unresolved
    let err = no_txindex_resolver.resolve_witness(witness).unwrap_err();
    assert!(
        matches!(&err, WitnessResolverError::ResolverIssue(_, msg) if msg.contains("-txindex")),
        "unexpected error: {err:?}"
    );
    // nor can it produce proofs
    let err = no_txindex_resolver.resolve_spv_proof(witness).unwrap_err();
    assert!(
        matches!(&err, WitnessResolverError::ResolverIssue(_, msg) if msg.contains("-txindex")),
        "unexpected error: {err:?}"
    );

    // but it does serve block headers, so it can verify the proof: wait for it to catch
    // up with the chain of the indexed node first
    let header = (0..50)
        .find_map(|_| {
            let header = no_txindex_resolver
                .get_block_header(proof.block_height)
                .ok();
            if header.is_none() {
                std::thread::sleep(Duration::from_millis(200));
            }
            header
        })
        .expect("the node with no transaction index does not sync");
    proof.validate(witness, &header).unwrap();
}

#[test]
fn spv_proofs_bitcoind() {
    initialize();

    // the bitcoind RPC is only exposed under the electrum profile
    if *INDEXER.get().unwrap() != Indexer::Electrum {
        return;
    }

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let issued_supply = 600;
    let contract_id = wlt_1.issue_nia(issued_supply, None);
    let schema_id = wlt_1.schema_id(contract_id);

    // 1st transfer: wlt_1 -> wlt_2, gets mined
    let (_, tx_1) = wlt_1.send(
        &mut wlt_2,
        TransferType::Blinded,
        contract_id,
        400,
        1000,
        None,
    );
    let witness_1 = txid_bp_to_bitcoin(tx_1.txid());

    // wlt_2 produces the SPV proof of its witness from a Bitcoin Core node
    let core_resolver = wlt_2.get_bitcoind_resolver();
    wlt_2.store_spv_proof(witness_1, &core_resolver);

    // the proof Core built verifies against the real block header: its locally computed
    // merkle branch is correct
    let proof = core_resolver.resolve_spv_proof(witness_1).unwrap();
    let header = core_resolver.get_block_header(proof.block_height).unwrap();
    proof.validate(witness_1, &header).unwrap();

    // 2nd transfer: wlt_2 -> wlt_1, its consignment carries the proof of the 1st witness
    let invoice = wlt_1.invoice(contract_id, schema_id, 200, InvoiceType::Blinded(None));
    let (consignment, tx_2, _, _) = wlt_2.pay_full(invoice, Some(1000), None, true, None);
    wlt_2.mine_tx(&txid_bp_to_bitcoin(tx_2.txid()), false);
    assert!(
        consignment
            .bundles
            .iter()
            .find(|wb| wb.witness_id() == witness_1)
            .unwrap()
            .spv_proof
            .is_some()
    );

    // wlt_1 validates and accepts through Core, with a resolver refusing to resolve the
    // 1st witness by TX, so both steps go through the SPV proof and Core's get_block_header
    let fallback = wlt_1.get_bitcoind_resolver();
    let spv_resolver = SpvOnlyResolver::with(&fallback, [witness_1]);
    wlt_1.accept_transfer_custom(consignment, None, &spv_resolver);
    wlt_1.check_allocations(
        contract_id,
        AssetSchema::Nia,
        vec![issued_supply - 400, 200],
        false,
    );
}

/// The ID of the lock to make on the bridge for the mint in `mint_tx`, as the recipient of
/// `consignment` would compute it
fn bfa_mint_lock_id(consignment: &Transfer, mint_tx: &Tx) -> LockId {
    let witness_id = txid_bp_to_bitcoin(mint_tx.txid());
    let mint = consignment
        .bundles
        .iter()
        .find(|wb| wb.witness_id() == witness_id)
        .unwrap()
        .bundle
        .known_transitions
        .iter()
        .find(|kt| kt.transition.transition_type == TS_MINT)
        .unwrap();
    LockId::with(mint.opid, witness_id)
}

#[rstest]
#[case(TT::Blinded, DT::Wpkh, DT::Wpkh)]
#[case(TT::Witness, DT::Wpkh, DT::Wpkh)]
#[case(TT::Blinded, DT::Tr, DT::Tr)]
#[case(TT::Witness, DT::Tr, DT::Tr)]
#[case(TT::Blinded, DT::Wpkh, DT::Tr)]
#[case(TT::Witness, DT::Wpkh, DT::Tr)]
#[case(TT::Blinded, DT::Tr, DT::Wpkh)]
#[case(TT::Witness, DT::Tr, DT::Wpkh)]
fn bfa_mint_and_transfer(
    #[case] transfer_type: TransferType,
    #[case] wlt_1_desc: DescriptorType,
    #[case] wlt_2_desc: DescriptorType,
) {
    println!("transfer_type {transfer_type:?} wlt_1_desc {wlt_1_desc:?} wlt_2_desc {wlt_2_desc:?}");

    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&wlt_1_desc);
    let mut wlt_2 = BpTestWallet::with_descriptor(&wlt_2_desc);

    let contract_id = wlt_1.issue_bfa(2, None);

    // no initial allocations
    wlt_1.check_allocations(contract_id, AssetSchema::Bfa, vec![], false);
    // the locks made on the bridge, as (lock ID, amount, beforeBlock): a claim is confirmed only by
    // a lock for the TX its mint is in
    let mut locks = vec![];

    // 1st mint
    let mint_amt_1: u64 = 1000;
    let before_block_1: u64 = 20_000_000;
    let (mint_consignment, mint_tx_1) = wlt_1.mint_bfa(contract_id, mint_amt_1, before_block_1);
    locks.push((
        bfa_mint_lock_id(&mint_consignment, &mint_tx_1),
        mint_amt_1,
        before_block_1,
    ));

    // validate the mint consignment with 3-phase validation
    let validation_config = ValidationConfig {
        chain_net: wlt_1.chain_net(),
        build_ops_dag: true,
        ..Default::default()
    };
    let mut pending_mint = mint_consignment
        .clone()
        .validate_deterministic(&AssetSchema::Bfa.schema_rules(), &validation_config)
        .unwrap();
    assert_dag_matches_consignment(
        pending_mint.pending().ops_dag.as_ref().unwrap(),
        &mint_consignment,
    );
    // a resolver connected to another chain is refused before it can confirm anything
    let wrong_chain_resolver = MockClaimResolver::new(BFA_CHAIN_ID + 1, |_claim| true);
    assert_eq!(
        pending_mint
            .resolve_all_claims(
                BridgedFungibleAsset::bridge_location(pending_mint.consignment().genesis())
                    .unwrap(),
                &wrong_chain_resolver
            )
            .unwrap_err(),
        ClaimResolverError::WrongChainId {
            expected: BFA_CHAIN_ID,
            actual: BFA_CHAIN_ID + 1,
        }
    );
    assert_eq!(pending_mint.pending().unresolved_claims().count(), 1);

    let claim_resolver = MockClaimResolver::new(BFA_CHAIN_ID, |claim| match claim {
        Claim::Lock {
            amount,
            before_block,
            ..
        } => locks.contains(&(LockId::from(claim), *amount, *before_block)),
    });
    let checked_claim_resolver = CheckedClaimResolver::with(
        &claim_resolver,
        BridgedFungibleAsset::bridge_location(pending_mint.consignment().genesis()).unwrap(),
    )
    .unwrap();
    for claim in pending_mint
        .pending()
        .unresolved_claims()
        .cloned()
        .collect::<Vec<_>>()
    {
        pending_mint
            .resolve_claim(&checked_claim_resolver, &claim)
            .unwrap();
    }
    pending_mint
        .pending()
        .resolve_all(&wlt_1.get_resolver())
        .unwrap();
    let validated_mint = pending_mint.finalize();
    assert_eq!(
        validated_mint.into_validation_status().validity(),
        Validity::Valid
    );

    wlt_1.check_allocations(contract_id, AssetSchema::Bfa, vec![mint_amt_1], false);

    // transfer bridged assets from wlt_1 to wlt_2
    let send_amt: u64 = 400;
    wlt_1.send_bfa(&mut wlt_2, transfer_type, contract_id, send_amt, 2000);

    let wlt_1_remaining = mint_amt_1 - send_amt;
    wlt_1.check_allocations(contract_id, AssetSchema::Bfa, vec![wlt_1_remaining], false);
    wlt_2.check_allocations(contract_id, AssetSchema::Bfa, vec![send_amt], false);

    // 2nd mint
    let mint_amt_2: u64 = 500;
    let before_block_2: u64 = before_block_1 + 100;
    let (mint_consignment_2, mint_tx_2) = wlt_1.mint_bfa(contract_id, mint_amt_2, before_block_2);
    locks.push((
        bfa_mint_lock_id(&mint_consignment_2, &mint_tx_2),
        mint_amt_2,
        before_block_2,
    ));

    let validation_config_2 = ValidationConfig {
        chain_net: wlt_1.chain_net(),
        build_ops_dag: true,
        ..Default::default()
    };
    let mut pending_mint_2 = mint_consignment_2
        .clone()
        .validate_deterministic(&AssetSchema::Bfa.schema_rules(), &validation_config_2)
        .unwrap();
    assert_dag_matches_consignment(
        pending_mint_2.pending().ops_dag.as_ref().unwrap(),
        &mint_consignment_2,
    );
    let claim_resolver_2 = MockClaimResolver::new(BFA_CHAIN_ID, |claim| match claim {
        Claim::Lock {
            amount,
            before_block,
            ..
        } => locks.contains(&(LockId::from(claim), *amount, *before_block)),
    });
    pending_mint_2
        .resolve_all_claims(
            BridgedFungibleAsset::bridge_location(pending_mint_2.consignment().genesis()).unwrap(),
            &claim_resolver_2,
        )
        .unwrap();
    pending_mint_2
        .pending()
        .resolve_all(&wlt_1.get_resolver())
        .unwrap();
    let validated_mint_2 = pending_mint_2.finalize();
    assert_eq!(
        validated_mint_2.into_validation_status().validity(),
        Validity::Valid
    );

    wlt_1.check_allocations(
        contract_id,
        AssetSchema::Bfa,
        vec![wlt_1_remaining, mint_amt_2],
        false,
    );

    // transfer all assets from wlt_1 to wlt_2
    let total_wlt_1 = wlt_1_remaining + mint_amt_2;
    wlt_1.send_bfa(&mut wlt_2, transfer_type, contract_id, total_wlt_1, 2000);

    wlt_1.check_allocations(contract_id, AssetSchema::Bfa, vec![], false);
    wlt_2.check_allocations(
        contract_id,
        AssetSchema::Bfa,
        vec![send_amt, total_wlt_1],
        false,
    );
}

#[test]
fn bfa_transfer_mint_right_only() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_bfa(2, None);
    let schema_id = wlt_1.schema_id(contract_id);
    let mint_amt: u64 = 1000;
    wlt_1.mint_bfa(contract_id, mint_amt, 20_000_000);

    let mint_rights_count = |wlt: &BpTestWallet| {
        wlt.contract_wrapper::<BridgedFungibleAsset>(contract_id)
            .mint_rights(Filter::Wallet(&wlt.wallet))
            .count()
    };
    assert_eq!(mint_rights_count(&wlt_1), 1);

    // wlt_2 receives both the assets and the mint right on the same UTXO
    let shared_utxo = wlt_2.get_utxo(None);
    wlt_1.send_bfa(
        &mut wlt_2,
        InvoiceType::Blinded(Some(shared_utxo)),
        contract_id,
        mint_amt,
        2000,
    );
    let invoice = wlt_2.invoice_void(
        contract_id,
        schema_id,
        fname!("mintRight"),
        InvoiceType::Blinded(Some(shared_utxo)),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_2.accept_transfer_bfa(consignment, |_claim| true);
    wlt_1.sync();
    assert_eq!(mint_rights_count(&wlt_1), 0);
    assert_eq!(mint_rights_count(&wlt_2), 1);
    wlt_2.check_allocations(contract_id, AssetSchema::Bfa, vec![mint_amt], false);
    let shared_outpoints = |wlt: &BpTestWallet| -> Vec<Outpoint> {
        wlt.contract_wrapper::<BridgedFungibleAsset>(contract_id)
            .mint_rights(Filter::Wallet(&wlt.wallet))
            .map(|r| r.unwrap().seal.outpoint().unwrap())
            .collect()
    };
    assert_eq!(shared_outpoints(&wlt_2), vec![shared_utxo]);

    // wlt_2 transfers back only the mint right: the assets on the same UTXO are moved to change
    let invoice = wlt_1.invoice_void(
        contract_id,
        schema_id,
        fname!("mintRight"),
        InvoiceType::Blinded(None),
    );
    let (consignment, tx, _, _) = wlt_2.pay_full(invoice, None, None, true, None);
    wlt_2.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_1.accept_transfer_bfa(consignment, |_claim| true);
    wlt_2.sync();
    assert_eq!(mint_rights_count(&wlt_1), 1);
    assert_eq!(mint_rights_count(&wlt_2), 0);
    wlt_1.check_allocations(contract_id, AssetSchema::Bfa, vec![], false);
    wlt_2.check_allocations(contract_id, AssetSchema::Bfa, vec![mint_amt], false);

    // the received right is usable
    wlt_1.mint_bfa(contract_id, 500, 20_000_100);
    wlt_1.check_allocations(contract_id, AssetSchema::Bfa, vec![500], false);

    // paying one mint right while holding several: a propagate takes exactly one mint right as
    // input, so the payment must not sweep up every right the wallet holds
    let contract_id = wlt_1.issue_bfa(2, None);
    let mint_rights_count = |wlt: &BpTestWallet| {
        wlt.contract_wrapper::<BridgedFungibleAsset>(contract_id)
            .mint_rights(Filter::Wallet(&wlt.wallet))
            .count()
    };
    assert_eq!(mint_rights_count(&wlt_1), 2);
    let invoice = wlt_2.invoice_void(
        contract_id,
        schema_id,
        fname!("mintRight"),
        InvoiceType::Blinded(None),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_2.accept_transfer_bfa(consignment, |_claim| true);
    wlt_1.sync();
    assert_eq!(mint_rights_count(&wlt_1), 1);
    assert_eq!(mint_rights_count(&wlt_2), 1);

    // two mint rights on the same UTXO: the one not paid cannot ride in the main transition, so
    // it is moved by an extra transition and has to remain a spendable allocation of the payer
    let shared_utxo = wlt_1.get_utxo(None);
    let contract_id = wlt_1.issue_bfa(2, Some(shared_utxo));
    let mint_right_outpoints = |wlt: &BpTestWallet| -> Vec<Outpoint> {
        wlt.contract_wrapper::<BridgedFungibleAsset>(contract_id)
            .mint_rights(Filter::Wallet(&wlt.wallet))
            .map(|r| r.unwrap().seal.outpoint().unwrap())
            .collect()
    };
    assert_eq!(mint_right_outpoints(&wlt_1), vec![shared_utxo, shared_utxo]);
    let invoice = wlt_2.invoice_void(
        contract_id,
        schema_id,
        fname!("mintRight"),
        InvoiceType::Blinded(None),
    );
    let (consignment, tx, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    wlt_2.accept_transfer_bfa(consignment, |_claim| true);
    wlt_1.sync();
    assert_eq!(mint_right_outpoints(&wlt_2).len(), 1);
    let remaining = mint_right_outpoints(&wlt_1);
    assert_eq!(remaining.len(), 1);
    assert_ne!(remaining[0], shared_utxo);

    // the right moved by the extra transition is usable
    wlt_1.mint_bfa(contract_id, 500, 20_000_200);
    wlt_1.check_allocations(contract_id, AssetSchema::Bfa, vec![500], false);
}

#[test]
fn bfa_burn() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let contract_id = wlt_1.issue_bfa(2, None);

    let mint_amt: u64 = 1000;
    wlt_1.mint_bfa(contract_id, mint_amt, 20_000_000);
    wlt_1.check_allocations(contract_id, AssetSchema::Bfa, vec![mint_amt], false);

    // helpers to address the asset allocation and the mint right separately, so that burning
    // one does not incidentally destroy the other
    let asset_outpoints = |wlt: &BpTestWallet| -> Vec<Outpoint> {
        wlt.contract_wrapper::<BridgedFungibleAsset>(contract_id)
            .allocations(Filter::Wallet(&wlt.wallet))
            .map(|a| a.unwrap().seal.outpoint().unwrap())
            .collect()
    };
    let mint_right_outpoint = |wlt: &BpTestWallet| -> Outpoint {
        wlt.contract_wrapper::<BridgedFungibleAsset>(contract_id)
            .mint_rights(Filter::Wallet(&wlt.wallet))
            .next()
            .expect("no mint right")
            .unwrap()
            .seal
            .outpoint()
            .unwrap()
    };

    // partial burn, leaving change
    let burn_amt: u64 = 400;
    wlt_1.burn_bfa(contract_id, asset_outpoints(&wlt_1), Some(burn_amt));
    let remaining = mint_amt - burn_amt;
    wlt_1.check_allocations(contract_id, AssetSchema::Bfa, vec![remaining], false);
    {
        let bfa = wlt_1.contract_wrapper::<BridgedFungibleAsset>(contract_id);
        assert_eq!(bfa.burn_amounts(), vec![Amount::from(burn_amt)]);
        assert_eq!(bfa.total_burned(), Amount::from(burn_amt));
    }

    // burn the remaining allocation in full
    wlt_1.burn_bfa(contract_id, asset_outpoints(&wlt_1), None);
    wlt_1.check_allocations(contract_id, AssetSchema::Bfa, vec![], false);
    {
        let bfa = wlt_1.contract_wrapper::<BridgedFungibleAsset>(contract_id);
        assert_eq!(bfa.total_burned(), Amount::from(mint_amt));
        assert_eq!(bfa.burn_amounts().len(), 2);
    }

    // Retiring only the mint right is a legal burn with no OS_ASSET input at all, so no burned
    // amount is recorded. This is the case that exercises the absent-`burnedAsset` path in
    // `bfa_lib_burn`; under the old metadata-based schema it required an explicit zero.
    wlt_1.burn_bfa(contract_id, vec![mint_right_outpoint(&wlt_1)], None);
    let bfa = wlt_1.contract_wrapper::<BridgedFungibleAsset>(contract_id);
    assert_eq!(bfa.total_burned(), Amount::from(mint_amt));
    assert_eq!(bfa.burn_amounts().len(), 2, "a zero entry was recorded");
}

#[rstest]
#[case(HistoryType::Linear, ReorgType::ChangeOrder)]
#[case(HistoryType::Linear, ReorgType::Revert)]
#[case(HistoryType::Branching, ReorgType::ChangeOrder)]
#[case(HistoryType::Branching, ReorgType::Revert)]
#[case(HistoryType::Merging, ReorgType::ChangeOrder)]
#[case(HistoryType::Merging, ReorgType::Revert)]
#[serial]
fn reorg_history(#[case] history_type: HistoryType, #[case] reorg_type: ReorgType) {
    println!("history_type {history_type:?} reorg_type {reorg_type:?}");

    initialize();
    connect_reorg_nodes();

    let mut wlt_1 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);
    let mut wlt_2 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);

    let contract_id = match history_type {
        HistoryType::Linear | HistoryType::Branching => wlt_1.issue_nia(600, None),
        HistoryType::Merging => {
            let asset_info = AssetInfo::default_nia(vec![400, 200]);
            wlt_1.issue_with_info(asset_info, vec![None, None], None, None)
        }
    };
    let schema_id = wlt_1.schema_id(contract_id);

    let utxo_wlt_1_1 = wlt_1.get_utxo(None);
    let utxo_wlt_1_2 = wlt_1.get_utxo(None);
    let utxo_wlt_2_1 = wlt_2.get_utxo(None);
    let utxo_wlt_2_2 = wlt_2.get_utxo(None);
    mine_custom(false, INSTANCE_2, 6);
    disconnect_reorg_nodes();

    let txs = match history_type {
        HistoryType::Linear => {
            let amt_0 = 590;
            let invoice = wlt_2.invoice(
                contract_id,
                schema_id,
                amt_0,
                InvoiceType::Blinded(Some(utxo_wlt_2_1)),
            );
            let (_, tx_0) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);

            let amt_1 = 100;
            let invoice = wlt_1.invoice(
                contract_id,
                schema_id,
                amt_1,
                InvoiceType::Blinded(Some(utxo_wlt_1_1)),
            );
            let (_, tx_1) = wlt_2.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);

            let amt_2 = 80;
            let invoice = wlt_2.invoice(
                contract_id,
                schema_id,
                amt_2,
                InvoiceType::Blinded(Some(utxo_wlt_2_2)),
            );
            let (_, tx_2) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);

            vec![tx_0, tx_1, tx_2]
        }
        HistoryType::Branching => {
            let amt_0 = 600;
            let invoice = wlt_2.invoice(
                contract_id,
                schema_id,
                amt_0,
                InvoiceType::Blinded(Some(utxo_wlt_2_1)),
            );
            let (_, tx_0) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);

            let amt_1 = 200;
            let invoice = wlt_1.invoice(
                contract_id,
                schema_id,
                amt_1,
                InvoiceType::Blinded(Some(utxo_wlt_1_1)),
            );
            let (_, tx_1) = wlt_2.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);

            let amt_2 = amt_0 - amt_1 - 1;
            let invoice = wlt_1.invoice(
                contract_id,
                schema_id,
                amt_2,
                InvoiceType::Blinded(Some(utxo_wlt_1_2)),
            );
            let (_, tx_2) = wlt_2.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);

            vec![tx_0, tx_1, tx_2]
        }
        HistoryType::Merging => {
            let amt_0 = 400;
            let invoice = wlt_2.invoice(
                contract_id,
                schema_id,
                amt_0,
                InvoiceType::Blinded(Some(utxo_wlt_2_1)),
            );
            let (_, tx_0) = wlt_1.send_to_invoice(&mut wlt_2, invoice, None, None, None);

            let amt_1 = 200;
            let invoice = wlt_2.invoice(
                contract_id,
                schema_id,
                amt_1,
                InvoiceType::Blinded(Some(utxo_wlt_2_2)),
            );
            let (_, tx_1) = wlt_1.send_to_invoice(&mut wlt_2, invoice, None, None, None);

            let amt_2 = amt_0 + amt_1 - 1;
            let invoice = wlt_1.invoice(
                contract_id,
                schema_id,
                amt_2,
                InvoiceType::Blinded(Some(utxo_wlt_1_1)),
            );
            let (_, tx_2) = wlt_2.send_to_invoice(&mut wlt_1, invoice, None, None, None);

            vec![tx_0, tx_1, tx_2]
        }
    };

    match (history_type, reorg_type) {
        (HistoryType::Linear, ReorgType::ChangeOrder) => {
            broadcast_tx_and_mine(&txs[2], INSTANCE_3);
            broadcast_tx_and_mine(&txs[1], INSTANCE_3);
            broadcast_tx_and_mine(&txs[0], INSTANCE_3);
            wlt_1.switch_to_instance(INSTANCE_3);
            wlt_2.switch_to_instance(INSTANCE_3);
            let wlt_1_alloc_1 = 10;
            let wlt_1_alloc_2 = 20;
            let wlt_2_alloc_1 = 490;
            let wlt_2_alloc_2 = 80;
            wlt_1.check_allocations(
                contract_id,
                schema_id,
                vec![wlt_1_alloc_1, wlt_1_alloc_2],
                false,
            );
            wlt_2.check_allocations(
                contract_id,
                schema_id,
                vec![wlt_2_alloc_1, wlt_2_alloc_2],
                false,
            );
        }
        (HistoryType::Linear | HistoryType::Branching, ReorgType::Revert) => {
            broadcast_tx_and_mine(&txs[1], INSTANCE_3);
            broadcast_tx_and_mine(&txs[2], INSTANCE_3);
            wlt_1.switch_to_instance(INSTANCE_3);
            wlt_2.switch_to_instance(INSTANCE_3);
            let wlt_1_alloc_1 = 600;
            wlt_1.check_allocations(contract_id, schema_id, vec![wlt_1_alloc_1], false);
            wlt_2.check_allocations(contract_id, schema_id, vec![], false);
        }
        (HistoryType::Branching, ReorgType::ChangeOrder) => {
            broadcast_tx_and_mine(&txs[1], INSTANCE_3);
            broadcast_tx_and_mine(&txs[2], INSTANCE_3);
            broadcast_tx_and_mine(&txs[0], INSTANCE_3);
            wlt_1.switch_to_instance(INSTANCE_3);
            wlt_2.switch_to_instance(INSTANCE_3);
            let wlt_1_alloc_1 = 200;
            let wlt_1_alloc_2 = 399;
            let wlt_2_alloc_1 = 1;
            wlt_1.check_allocations(
                contract_id,
                schema_id,
                vec![wlt_1_alloc_1, wlt_1_alloc_2],
                false,
            );
            wlt_2.check_allocations(contract_id, schema_id, vec![wlt_2_alloc_1], false);
        }
        (HistoryType::Merging, ReorgType::ChangeOrder) => {
            broadcast_tx_and_mine(&txs[1], INSTANCE_3);
            broadcast_tx_and_mine(&txs[0], INSTANCE_3);
            broadcast_tx_and_mine(&txs[2], INSTANCE_3);
            wlt_1.switch_to_instance(INSTANCE_3);
            wlt_2.switch_to_instance(INSTANCE_3);
            let wlt_1_alloc_1 = 599;
            let wlt_2_alloc_1 = 1;
            wlt_1.check_allocations(contract_id, schema_id, vec![wlt_1_alloc_1], false);
            wlt_2.check_allocations(contract_id, schema_id, vec![wlt_2_alloc_1], false);
        }
        (HistoryType::Merging, ReorgType::Revert) => {
            broadcast_tx_and_mine(&txs[1], INSTANCE_3);
            broadcast_tx_and_mine(&txs[2], INSTANCE_3);
            wlt_1.switch_to_instance(INSTANCE_3);
            wlt_2.switch_to_instance(INSTANCE_3);
            let wlt_1_alloc_1 = 400;
            let _wlt_2_alloc_1 = 200;
            wlt_1.check_allocations(contract_id, schema_id, vec![wlt_1_alloc_1], false);
            // this checks 0 allocations instead of vec![_wlt_2_alloc_1]
            // because funds are burnt in this case
            // to avoid this sender & acceptor should check mining depth of history when merging
            wlt_2.check_allocations(contract_id, schema_id, vec![], false);
        }
    }

    mine_custom(false, INSTANCE_3, 3);
    connect_reorg_nodes();
    mine_custom(false, INSTANCE_2, 3);
    wlt_1.switch_to_instance(INSTANCE_2);
    wlt_2.switch_to_instance(INSTANCE_2);

    let mut wlt_3 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);

    match history_type {
        HistoryType::Linear => {
            let wlt_1_alloc_1 = 10;
            let wlt_1_alloc_2 = 20;
            let wlt_1_amt = wlt_1_alloc_1 + wlt_1_alloc_2;
            let wlt_2_alloc_1 = 490;
            let wlt_2_alloc_2 = 80;
            let wlt_2_amt = wlt_2_alloc_1 + wlt_2_alloc_2;
            wlt_1.check_allocations(
                contract_id,
                schema_id,
                vec![wlt_1_alloc_1, wlt_1_alloc_2],
                false,
            );
            wlt_2.check_allocations(
                contract_id,
                schema_id,
                vec![wlt_2_alloc_1, wlt_2_alloc_2],
                false,
            );
            wlt_1.send(
                &mut wlt_3,
                TransferType::Witness,
                contract_id,
                wlt_1_amt,
                1000,
                None,
            );
            wlt_2.send(
                &mut wlt_3,
                TransferType::Witness,
                contract_id,
                wlt_2_amt,
                1000,
                None,
            );
            wlt_3.check_allocations(contract_id, schema_id, vec![wlt_1_amt, wlt_2_amt], false);
        }
        HistoryType::Branching => {
            let wlt_1_alloc_1 = 200;
            let wlt_1_alloc_2 = 399;
            let wlt_1_amt = wlt_1_alloc_1 + wlt_1_alloc_2;
            let wlt_2_alloc_1 = 1;
            let wlt_2_amt = wlt_2_alloc_1;
            wlt_1.check_allocations(
                contract_id,
                schema_id,
                vec![wlt_1_alloc_1, wlt_1_alloc_2],
                false,
            );
            wlt_2.check_allocations(contract_id, schema_id, vec![wlt_2_alloc_1], false);
            wlt_1.send(
                &mut wlt_3,
                TransferType::Witness,
                contract_id,
                wlt_1_amt,
                1000,
                None,
            );
            wlt_2.send(
                &mut wlt_3,
                TransferType::Witness,
                contract_id,
                wlt_2_amt,
                1000,
                None,
            );
            wlt_3.check_allocations(contract_id, schema_id, vec![wlt_1_amt, wlt_2_amt], false);
        }
        HistoryType::Merging => {
            let wlt_1_alloc_1 = 599;
            let wlt_1_amt = wlt_1_alloc_1;
            let wlt_2_alloc_1 = 1;
            let wlt_2_amt = wlt_2_alloc_1;
            wlt_1.check_allocations(contract_id, schema_id, vec![wlt_1_alloc_1], false);
            wlt_2.check_allocations(contract_id, schema_id, vec![wlt_2_alloc_1], false);
            wlt_1.send(
                &mut wlt_3,
                TransferType::Witness,
                contract_id,
                wlt_1_amt,
                1000,
                None,
            );
            wlt_2.send(
                &mut wlt_3,
                TransferType::Witness,
                contract_id,
                wlt_2_amt,
                1000,
                None,
            );
            wlt_3.check_allocations(contract_id, schema_id, vec![wlt_1_amt, wlt_2_amt], false);
        }
    }
}

#[rstest]
#[case(HistoryType::Linear)]
#[case(HistoryType::Branching)]
#[case(HistoryType::Merging)]
#[serial]
fn reorg_revert_multiple(#[case] history_type: HistoryType) {
    println!("history_type {history_type:?}");

    initialize();
    connect_reorg_nodes();

    let mut wlt_1 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);
    let mut wlt_2 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);

    let contract_id = match history_type {
        HistoryType::Linear | HistoryType::Branching => wlt_1.issue_nia(600, None),
        HistoryType::Merging => {
            let asset_info = AssetInfo::default_nia(vec![400, 200]);
            wlt_1.issue_with_info(asset_info, vec![None, None], None, None)
        }
    };
    let schema_id = wlt_1.schema_id(contract_id);

    let utxo_wlt_1_1 = wlt_1.get_utxo(None);
    let utxo_wlt_1_2 = wlt_1.get_utxo(None);
    let utxo_wlt_2_1 = wlt_2.get_utxo(None);
    let utxo_wlt_2_2 = wlt_2.get_utxo(None);
    mine_custom(false, INSTANCE_2, 6);
    disconnect_reorg_nodes();

    let txs = match history_type {
        HistoryType::Linear => {
            let amt_0 = 590;
            let invoice = wlt_2.invoice(
                contract_id,
                schema_id,
                amt_0,
                InvoiceType::Blinded(Some(utxo_wlt_2_1)),
            );
            let (_, tx_0) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);

            let amt_1 = 100;
            let invoice = wlt_1.invoice(
                contract_id,
                schema_id,
                amt_1,
                InvoiceType::Blinded(Some(utxo_wlt_1_1)),
            );
            let (_, tx_1) = wlt_2.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);

            let amt_2 = 80;
            let invoice = wlt_2.invoice(
                contract_id,
                schema_id,
                amt_2,
                InvoiceType::Blinded(Some(utxo_wlt_2_2)),
            );
            let (_, tx_2) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);

            vec![tx_0, tx_1, tx_2]
        }
        HistoryType::Branching => {
            let amt_0 = 600;
            let invoice = wlt_2.invoice(
                contract_id,
                schema_id,
                amt_0,
                InvoiceType::Blinded(Some(utxo_wlt_2_1)),
            );
            let (_, tx_0) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);

            let amt_1 = 200;
            let invoice = wlt_1.invoice(
                contract_id,
                schema_id,
                amt_1,
                InvoiceType::Blinded(Some(utxo_wlt_1_1)),
            );
            let (_, tx_1) = wlt_2.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);

            let amt_2 = amt_0 - amt_1 - 1;
            let invoice = wlt_1.invoice(
                contract_id,
                schema_id,
                amt_2,
                InvoiceType::Blinded(Some(utxo_wlt_1_2)),
            );
            let (_, tx_2) = wlt_2.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);

            vec![tx_0, tx_1, tx_2]
        }
        HistoryType::Merging => {
            let amt_0 = 400;
            let invoice = wlt_2.invoice(
                contract_id,
                schema_id,
                amt_0,
                InvoiceType::Blinded(Some(utxo_wlt_2_1)),
            );
            let (_, tx_0) = wlt_1.send_to_invoice(&mut wlt_2, invoice, None, None, None);
            let tx_0_txid = txid_bp_to_bitcoin(tx_0.txid());

            let amt_1 = 200;
            let invoice = wlt_2.invoice(
                contract_id,
                schema_id,
                amt_1,
                InvoiceType::Blinded(Some(utxo_wlt_2_2)),
            );
            let (_, tx_1) = wlt_1.send_to_invoice(&mut wlt_2, invoice, None, None, None);

            let amt_2 = amt_0 + amt_1 - 1;
            let invoice = wlt_1.invoice(
                contract_id,
                schema_id,
                amt_2,
                InvoiceType::Blinded(Some(utxo_wlt_1_1)),
            );
            // sender checks if it's safe to merge allocations
            let height_pre_transfer = get_height_custom(INSTANCE_2);
            let allocations = wlt_2.contract_fungible_allocations(contract_id, false);
            let utxos: Vec<(Outpoint, Txid)> = allocations
                .iter()
                .map(|a| (a.seal.to_outpoint(), a.witness.unwrap()))
                .collect();
            let safe_height = height_pre_transfer - 6; // min 6 confirmations
            for (utxo, txid) in utxos {
                let height = if txid == tx_0_txid {
                    height_pre_transfer - 1
                } else {
                    height_pre_transfer
                };
                let assets_history =
                    wlt_2.get_outpoint_unsafe_history(utxo, NonZeroU32::new(safe_height).unwrap());
                let expected_history = HashMap::from([(
                    contract_id,
                    HashMap::from([(height, HashSet::from([txid]))]),
                )]);
                assert_eq!(assets_history, expected_history);
            }
            // sender proceeds with the tranfer even if there's unsafe history
            let (consignment, tx_2, _, _) = wlt_2.pay_full(invoice, None, None, true, None);
            let txid = txid_bp_to_bitcoin(tx_2.txid());
            wlt_2.mine_tx(&txid, false);
            // receiver checks if it's safe to receive allocations
            let safe_height = height_pre_transfer; // min 1 confirmation
            let asset_schema = AssetSchema::from(consignment.schema_id());
            let asset_schema_rules = asset_schema.schema_rules();
            let validation_config = ValidationConfig {
                chain_net: wlt_1.chain_net(),
                safe_height: Some(NonZeroU32::new(safe_height).unwrap()),
                ..Default::default()
            };
            let validated_consignment = consignment
                .clone()
                .validate(
                    &asset_schema_rules,
                    &wlt_1.get_resolver(),
                    &validation_config,
                )
                .unwrap();
            let validation_status = validated_consignment.clone().into_validation_status();
            assert_eq!(validation_status.warnings.len(), 1);
            let unsafe_height = height_pre_transfer + 1;
            let unsafe_history_map = HashMap::from([(unsafe_height, HashSet::from([txid]))]);
            assert!(
                matches!(&validation_status.warnings[0], Warning::UnsafeHistory(map) if *map == unsafe_history_map)
            );
            // receiver decides to accept the consignment even if there's unsafe history
            wlt_1.accept_transfer(consignment.clone(), None);
            wlt_2.sync();

            vec![tx_0, tx_1, tx_2]
        }
    };

    broadcast_tx_and_mine(&txs[1], INSTANCE_3);
    wlt_1.switch_to_instance(INSTANCE_3);
    wlt_2.switch_to_instance(INSTANCE_3);
    let (wlt_1_allocs, wlt_2_allocs) = match history_type {
        HistoryType::Linear | HistoryType::Branching => (vec![600], vec![]),
        HistoryType::Merging => (vec![400], vec![200]),
    };
    wlt_1.check_allocations(contract_id, schema_id, wlt_1_allocs, false);
    wlt_2.check_allocations(contract_id, schema_id, wlt_2_allocs, false);
    broadcast_tx_and_mine(&txs[2], INSTANCE_3);
    wlt_1.sync_and_update_witnesses(None);
    wlt_2.sync_and_update_witnesses(None);
    let (wlt_1_allocs, wlt_2_allocs) = match history_type {
        HistoryType::Linear | HistoryType::Branching => (vec![600], vec![]),
        HistoryType::Merging => (vec![400], vec![]), // funds are burnt
    };
    wlt_1.check_allocations(contract_id, schema_id, wlt_1_allocs, false);
    wlt_2.check_allocations(contract_id, schema_id, wlt_2_allocs, false);
    broadcast_tx_and_mine(&txs[0], INSTANCE_3);
    wlt_1.sync_and_update_witnesses(None);
    wlt_2.sync_and_update_witnesses(None);
    let (wlt_1_allocs, wlt_2_allocs) = match history_type {
        HistoryType::Linear => (vec![10, 20], vec![490, 80]),
        HistoryType::Branching => (vec![200, 399], vec![1]),
        HistoryType::Merging => (vec![599], vec![1]),
    };
    wlt_1.check_allocations(contract_id, schema_id, wlt_1_allocs, false);
    wlt_2.check_allocations(contract_id, schema_id, wlt_2_allocs, false);
}

#[rstest]
#[case(false)]
#[case(true)]
#[serial]
fn revert_genesis(#[case] with_transfers: bool) {
    println!("with_transfers {with_transfers}");

    initialize();
    // connecting before disconnecting since disconnect is not idempotent
    connect_reorg_nodes();
    disconnect_reorg_nodes();

    let mut wlt = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);

    let issued_supply = 600;
    let utxo = wlt.get_utxo(None);
    let contract_id = wlt.issue_nia(issued_supply, Some(&utxo));
    let schema_id = wlt.schema_id(contract_id);

    wlt.check_allocations(contract_id, schema_id, vec![issued_supply], false);

    if with_transfers {
        let mut recv_wlt = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);
        let amt = 200;
        wlt.send(
            &mut recv_wlt,
            TransferType::Blinded,
            contract_id,
            amt,
            1000,
            None,
        );
        wlt.check_allocations(contract_id, schema_id, vec![issued_supply - amt], false);
    }

    assert!(matches!(
        wlt.get_witness_ord(&utxo.txid),
        WitnessOrd::Mined(_)
    ));
    wlt.switch_to_instance(INSTANCE_3);
    assert_eq!(wlt.get_witness_ord(&utxo.txid), WitnessOrd::Archived);

    wlt.sync();
    let utxos = wlt.list_unspents();
    assert!(utxos.is_empty());

    wlt.check_allocations(contract_id, schema_id, vec![], false);
}

#[serial]
#[test]
fn reorg_partial_bundle_ancestry() {
    // Build this RGB history (each arrow is one transition; B1 is a single
    // bundle containing two transitions with independent ancestries):
    //
    //   wlt_2 issues 700
    //     ├─ T_pre: 300 ──────────────► wlt_3            (pre-fork, both chains)
    //     ├─ T0:  400 ► wlt_1 (blinded utxo_1_1)         (instance 2 ONLY)
    //     └─ T1 (wlt_3): 300 ► wlt_1 (blinded utxo_1_2)  (both chains)
    //   B1 (single tx, single bundle, both chains):
    //     tr_archived: T0's 400 ► wlt_1 self (utxo_1_3)  (sorts LAST by opid)
    //     tr_valid:    T1's 300 ► wlt_1 self (utxo_1_4)  (sorts FIRST, childless)
    //   B2 (both chains): tr_archived's 400 ► wlt_2, spent by wlt_1 minus 1 rgb change
    //
    // Every bitcoin outpoint used as a seal or tx input exists on both reorg
    // instances, and all witnesses except T0's are mined on both chains: after
    // switching to INSTANCE_3 only T0's witness becomes Archived. Blinded
    // seals make this possible, since a transfer's witness tx does not spend
    // the previous witness tx's outputs. After the reorg, tr_archived and its
    // descendant B2 must become invalid, while tr_valid, whose ancestry is
    // untouched, must remain valid and spendable.

    // amount received via T0 and moved by tr_archived: its history gets
    // reverted by the reorg. Kept larger than amt_valid so that RGB coin
    // selection, which picks the largest allocation first, spends this branch
    // when building B2
    let amt_archived = 400;
    // amount received via T1 and moved by tr_valid: its history is untouched
    // by the reorg
    let amt_valid = 300;

    initialize();
    connect_reorg_nodes();

    let mut wlt_1 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);
    let mut wlt_2 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);
    let mut wlt_3 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);

    let asset_schema = AssetSchema::Nia;
    let contract_id = wlt_2.issue_with_info(
        AssetInfo::default_nia(vec![amt_archived + amt_valid]),
        vec![None],
        None,
        None,
    );
    let schema_id = wlt_2.schema_id(contract_id);

    // create all the bitcoin UTXOs used as seals while the reorg nodes are
    // still connected, so they exist on both chains
    let utxo_1_1 = wlt_1.get_utxo(None);
    let utxo_1_2 = wlt_1.get_utxo(None);
    let utxo_1_3 = wlt_1.get_utxo(None);
    let utxo_1_4 = wlt_1.get_utxo(None);
    let utxo_2_1 = wlt_2.get_utxo(None);
    let utxo_3_1 = wlt_3.get_utxo(None);
    // T_pre: move amt_valid to wlt_3 pre-fork, so that T1 below spends only
    // pre-fork bitcoin inputs and can be mined on both chains
    wlt_2.send(
        &mut wlt_3,
        InvoiceType::Blinded(None),
        contract_id,
        amt_valid,
        1000,
        None,
    );
    mine_custom(false, INSTANCE_2, 6);
    disconnect_reorg_nodes();

    // T0: mined on instance 2 only, will become Archived after the reorg
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt_archived,
        InvoiceType::Blinded(Some(utxo_1_1)),
    );
    let (_, tx_t0) = wlt_2.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);

    // T1: mined on both instances, stays valid after the reorg
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt_valid,
        InvoiceType::Blinded(Some(utxo_1_2)),
    );
    let (_, tx_t1) = wlt_3.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);
    broadcast_tx_and_mine(&tx_t1, INSTANCE_3);

    wlt_1.check_allocations(
        contract_id,
        asset_schema,
        vec![amt_valid, amt_archived],
        false,
    );

    // B1: single tx spending utxo_1_1 + utxo_1_2, whose bundle contains two
    // transitions, one per received allocation (a shape the standard pay flow
    // never produces for a single contract, but batched transfers do)
    let contract_data = wlt_1.stock().contract_data(contract_id).unwrap();
    let assignment_type = *contract_data
        .rules
        .schema()
        .assignment_types_for_state(asset_schema.default_state_type())
        .first()
        .unwrap();
    let transition_type = contract_data
        .rules
        .schema()
        .default_transition_for_assignment(assignment_type);
    let find_opout = |wlt: &BpTestWallet, utxo: Outpoint, amt: u64| {
        wlt.contract_assignments_for(contract_id, vec![utxo])
            .into_values()
            .flat_map(|s| s.into_iter())
            .find(|(_, s)| matches!(s, AllocatedState::Amount(a) if a.as_u64() == amt))
            .unwrap()
            .0
    };
    let opout_archived = find_opout(&wlt_1, utxo_1_1, amt_archived);
    let opout_valid = find_opout(&wlt_1, utxo_1_2, amt_valid);

    let (mut psbt, _psbt_meta) = wlt_1.construct_psbt(vec![utxo_1_1, utxo_1_2], vec![], None);
    psbt.construct_output_expect(ScriptPubkey::op_return(&[]), Sats::ZERO)
        .set_opret_host();
    psbt.set_rgb_close_method(CloseMethod::OpretFirst);

    // tr_valid: moves amt_valid to wlt_1's own utxo_1_4; it will have no
    // descendants and must be visited first when iterating the bundle's
    // transitions in opid order
    let state_valid = asset_schema.allocated_state(amt_valid);
    let mut builder = wlt_1
        .wallet
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    builder = builder.add_input(opout_valid, state_valid.clone()).unwrap();
    let seal_valid = BuilderSeal::Revealed(GraphSeal::new_random(utxo_1_4.txid, utxo_1_4.vout));
    builder = builder
        .add_owned_state_raw(*assignment_type, seal_valid, state_valid)
        .unwrap();
    let tr_valid = builder.complete_transition().unwrap();
    let opid_valid = tr_valid.id();

    // tr_archived: moves amt_archived to wlt_1's own utxo_1_3; its future
    // descendant must be reachable only through the bundle's last opid
    let state_archived = asset_schema.allocated_state(amt_archived);
    let mut builder = wlt_1
        .wallet
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    builder = builder
        .add_input(opout_archived, state_archived.clone())
        .unwrap();
    let seal_archived = BuilderSeal::Revealed(GraphSeal::new_random(utxo_1_3.txid, utxo_1_3.vout));
    builder = builder
        .add_owned_state_raw(*assignment_type, seal_archived, state_archived)
        .unwrap();
    let mut tr_archived = builder.complete_transition().unwrap();
    while tr_archived.id() < opid_valid {
        tr_archived.nonce -= 1;
    }

    psbt.push_rgb_transition(tr_valid).unwrap();
    psbt.push_rgb_transition(tr_archived).unwrap();

    psbt.set_as_unmodifiable();
    let fascia = psbt.rgb_commit().unwrap();
    let tx = wlt_1.sign_finalize_extract(&mut psbt);
    let txid = tx.txid();
    wlt_1.broadcast_tx(&tx);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(txid), false);
    broadcast_tx_and_mine(&tx, INSTANCE_3);

    // self-transfer: consuming the fascia is enough for wlt_1 to see both
    // moved allocations, no consignment needed
    wlt_1.consume_fascia(fascia, txid);
    wlt_1.sync_and_update_witnesses(None);

    wlt_1.check_allocations(
        contract_id,
        asset_schema,
        vec![amt_valid, amt_archived],
        false,
    );

    // B2: descendant of tr_archived only (coin selection picks the largest
    // allocation, amt_archived on utxo_1_3); mined on both instances
    let invoice = wlt_2.invoice(
        contract_id,
        schema_id,
        amt_archived - 1,
        InvoiceType::Blinded(Some(utxo_2_1)),
    );
    let (consignment, tx_b2, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx_b2.txid()), false);
    broadcast_tx_and_mine(&tx_b2, INSTANCE_3);
    wlt_2.accept_transfer(consignment, None);
    wlt_1.sync();

    wlt_1.check_allocations(contract_id, asset_schema, vec![1, amt_valid], false);
    wlt_2.check_allocations(contract_id, asset_schema, vec![amt_archived - 1], false);

    // reorg: only T0's witness disappears, B1's and B2's witnesses stay mined
    wlt_1.switch_to_instance(INSTANCE_3);
    wlt_2.switch_to_instance(INSTANCE_3);
    wlt_3.switch_to_instance(INSTANCE_3);
    assert_eq!(
        wlt_1.get_witness_ord(&txid_bp_to_bitcoin(tx_t0.txid())),
        WitnessOrd::Archived
    );
    assert!(matches!(
        wlt_1.get_witness_ord(&txid_bp_to_bitcoin(tx_b2.txid())),
        WitnessOrd::Mined(_)
    ));
    wlt_1.sync_and_update_witnesses(None);
    wlt_2.sync_and_update_witnesses(None);
    wlt_3.sync_and_update_witnesses(None);

    // tr_archived descends from the archived T0, so it and its descendant B2
    // must be invalid: wlt_1 must not show B2's rgb change of 1. tr_valid's
    // ancestry is untouched by the reorg, so its amt_valid must survive.
    wlt_1.check_allocations(contract_id, asset_schema, vec![amt_valid], false);
    // wlt_2 gets back the allocation T0 consumed, while the amount received
    // via the now-invalid B2 must be gone
    wlt_2.check_allocations(contract_id, asset_schema, vec![amt_archived], false);

    // prove that tr_valid is still spendable end-to-end: spend it and have
    // the receiver validate and accept (blinded on a pre-fork utxo, as the
    // instance 3 miner may lack the mature funds needed to create a new one)
    let invoice = wlt_3.invoice(
        contract_id,
        schema_id,
        amt_valid,
        InvoiceType::Blinded(Some(utxo_3_1)),
    );
    wlt_1.send_to_invoice(&mut wlt_3, invoice, Some(1000), None, None);
    wlt_3.check_allocations(contract_id, asset_schema, vec![amt_valid], false);
}

#[serial]
#[test]
fn reorg_reaccept_transfer() {
    initialize();
    connect_reorg_nodes();

    let mut wlt_1 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);
    let mut wlt_2 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);

    let amt = 400;
    let asset_schema = AssetSchema::Nia;
    let contract_id =
        wlt_2.issue_with_info(AssetInfo::default_nia(vec![amt]), vec![None], None, None);
    let schema_id = wlt_2.schema_id(contract_id);

    // create the seal utxos while the reorg nodes are still connected, so
    // they exist on both chains
    let utxo_1_1 = wlt_1.get_utxo(None);
    let utxo_1_2 = wlt_1.get_utxo(None);
    mine_custom(false, INSTANCE_2, 6);
    disconnect_reorg_nodes();

    // T0: mined on instance 2 only
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt,
        InvoiceType::Blinded(Some(utxo_1_1)),
    );
    let (consignment_t0, tx_t0) =
        wlt_2.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);

    // T1: self-transfer descending from T0, mined on both instances (its
    // bitcoin input utxo_1_1 exists on both chains)
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt,
        InvoiceType::Blinded(Some(utxo_1_2)),
    );
    let (consignment_t1, tx_t1, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx_t1.txid()), false);
    broadcast_tx_and_mine(&tx_t1, INSTANCE_3);
    wlt_1.accept_transfer(consignment_t1, None);
    wlt_1.sync();
    wlt_1.check_allocations(contract_id, asset_schema, vec![amt], false);

    // reorg: only T0's witness disappears; both T0's operation and its
    // descendant T1's operation become invalid
    wlt_1.switch_to_instance(INSTANCE_3);
    assert_eq!(
        wlt_1.get_witness_ord(&txid_bp_to_bitcoin(tx_t0.txid())),
        WitnessOrd::Archived
    );
    assert!(matches!(
        wlt_1.get_witness_ord(&txid_bp_to_bitcoin(tx_t1.txid())),
        WitnessOrd::Mined(_)
    ));
    wlt_1.sync_and_update_witnesses(None);
    wlt_1.check_allocations(contract_id, asset_schema, vec![], false);

    // T0 gets mined on instance 3 as well and the sender re-sends the same
    // consignment, which contains T0's operation but not T1's: accepting it
    // must revalidate T0's operation and also its descendants, since their
    // ancestry is fully valid again
    broadcast_tx_and_mine(&tx_t0, INSTANCE_3);
    wlt_1.accept_transfer(consignment_t0, None);
    // updating witnesses cannot revalidate here: accepting the consignment
    // has already refreshed the witness ord, so no ord change is detected
    wlt_1.sync_and_update_witnesses(None);
    wlt_1.check_allocations(contract_id, asset_schema, vec![amt], false);
}

#[serial]
#[test]
fn reorg_between_validation_and_accept() {
    initialize();
    connect_reorg_nodes();

    let mut wlt_1 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);
    let mut wlt_2 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);

    let amt = 400;
    let asset_schema = AssetSchema::Nia;
    let contract_id =
        wlt_2.issue_with_info(AssetInfo::default_nia(vec![amt]), vec![None], None, None);
    let schema_id = wlt_2.schema_id(contract_id);

    // create the seal utxos while the reorg nodes are still connected, so
    // they exist on both chains
    let utxo_1_1 = wlt_1.get_utxo(None);
    let utxo_1_2 = wlt_1.get_utxo(None);
    mine_custom(false, INSTANCE_2, 6);
    disconnect_reorg_nodes();

    // T0: mined on instance 2 only
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt,
        InvoiceType::Blinded(Some(utxo_1_1)),
    );
    let (consignment_t0, tx_t0) =
        wlt_2.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);

    // T1: self-transfer descending from T0, mined on both instances (its
    // bitcoin input utxo_1_1 exists on both chains)
    let invoice = wlt_1.invoice(
        contract_id,
        schema_id,
        amt,
        InvoiceType::Blinded(Some(utxo_1_2)),
    );
    let (consignment_t1, tx_t1, _, _) = wlt_1.pay_full(invoice, None, None, true, None);
    wlt_1.mine_tx(&txid_bp_to_bitcoin(tx_t1.txid()), false);
    broadcast_tx_and_mine(&tx_t1, INSTANCE_3);
    wlt_1.accept_transfer(consignment_t1, None);
    wlt_1.sync();
    wlt_1.check_allocations(contract_id, asset_schema, vec![amt], false);

    // the sender re-sends the T0 consignment and the receiver validates it
    // while T0 is still mined
    let asset_schema = AssetSchema::from(consignment_t0.schema_id());
    let asset_schema_rules = asset_schema.schema_rules();
    let validation_config = ValidationConfig {
        chain_net: wlt_1.chain_net(),
        ..Default::default()
    };
    let validated_t0 = consignment_t0
        .validate(
            &asset_schema_rules,
            &wlt_1.get_resolver(),
            &validation_config,
        )
        .unwrap();

    // reorg happening between validation and accept, before the wallet has a
    // chance to update its witnesses: T0's witness disappears
    wlt_1.change_instance(INSTANCE_3);
    assert_eq!(
        wlt_1.get_witness_ord(&txid_bp_to_bitcoin(tx_t0.txid())),
        WitnessOrd::Archived
    );

    // the accept re-resolves T0's witness, finds it Archived and fails; as a
    // side effect it stores the archived ord and invalidates T0's operation
    // together with its descendant T1's operation
    let resolver = wlt_1.get_resolver();
    let res = wlt_1
        .wallet
        .stock_mut()
        .accept_transfer(validated_t0, resolver);
    assert!(matches!(res, Err(StockError::AbsentValidWitness)));
    wlt_1.check_allocations(contract_id, asset_schema, vec![], false);

    // the failed accept stored the archived ord, so updating witnesses
    // detects no ord change: the state must be coherent already
    wlt_1.sync_and_update_witnesses(None);
    wlt_1.check_allocations(contract_id, asset_schema, vec![], false);
}

/// The known transition with id `opid` in `consignment`.
fn known_transition(consignment: &Transfer, opid: OpId) -> &Transition {
    consignment
        .bundles
        .iter()
        .find_map(|wb| wb.bundle.get_transition(opid))
        .expect("the transition is known to the consignment")
}

/// The id of the last known transition of the last bundle of `consignment`.
fn last_opid(consignment: &Transfer) -> OpId {
    consignment
        .bundles
        .last()
        .unwrap()
        .bundle
        .known_transitions
        .last()
        .unwrap()
        .opid
}

/// Every opout assigned by the known transition `opid` of `consignment`.
fn transition_opouts(consignment: &Transfer, opid: OpId) -> BTreeSet<Opout> {
    known_transition(consignment, opid)
        .assignments
        .iter()
        .flat_map(|(ty, ta)| (0..ta.len_u16()).map(move |no| Opout::new(opid, *ty, no)))
        .collect()
}

#[test]
fn spent_opouts_and_terminal_ops_of_transfers() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(600, None);
    let schema_id = wlt_1.schema_id(contract_id);

    // genesis -> t1: 100 to wlt_2, change to wlt_1
    let invoice = wlt_2.invoice(contract_id, schema_id, 100, InvoiceType::Witness);
    let (consignment, _) =
        wlt_1.send_to_invoice(&mut wlt_2, invoice.clone(), Some(1000), None, None);
    let t1 = last_opid(&consignment);
    let t1_opouts = transition_opouts(&consignment, t1);
    let t1_received = invoice_assignments(&consignment, &invoice)
        .into_iter()
        .map(|m| m.opout)
        .collect::<BTreeSet<_>>();
    assert_eq!(t1_opouts.len(), 2, "recipient and change");
    assert_eq!(t1_received.len(), 1);
    assert!(t1_received.is_subset(&t1_opouts));

    // t1 is the only terminal op and spends the genesis allocation
    assert_eq!(consignment.terminal_ops(), bset![t1]);
    assert_eq!(
        consignment.spent_opouts(),
        known_transition(&consignment, t1)
            .inputs
            .iter()
            .copied()
            .collect()
    );

    // t1 -> t2: 30 to wlt_3, change to wlt_2
    let invoice = wlt_3.invoice(contract_id, schema_id, 30, InvoiceType::Blinded(None));
    let (consignment, _) =
        wlt_2.send_to_invoice(&mut wlt_3, invoice.clone(), Some(1000), None, None);
    let t2 = last_opid(&consignment);
    let t2_opouts = transition_opouts(&consignment, t2);
    assert_eq!(t2_opouts.len(), 2, "recipient and change");

    // t2 is the only terminal op, and its inputs are spent along with the genesis allocation
    let terminal_ops = consignment.terminal_ops();
    assert_eq!(terminal_ops, bset![t2]);
    let spent = consignment.spent_opouts();
    let t2_inputs = known_transition(&consignment, t2)
        .inputs
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    assert_eq!(t2_inputs, t1_received);
    assert!(t2_inputs.is_subset(&spent));
    assert!(t2_opouts.iter().all(|opout| !spent.contains(opout)));
    // the change of t1 is neither spent nor an output of a terminal op
    let [t1_change] = t1_opouts
        .difference(&t1_received)
        .copied()
        .collect::<Vec<_>>()[..]
    else {
        panic!("one change output expected")
    };
    assert!(!spent.contains(&t1_change));
    assert!(!terminal_ops.contains(&t1_change.op));
}

#[test]
fn spent_opouts_and_terminal_ops_of_burns() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_ifa(999, None, vec![]);
    let utxo = wlt_2.get_utxo(None);
    wlt_1.send_ifa(
        &mut wlt_2,
        InvoiceType::Blinded(Some(utxo)),
        contract_id,
        300,
    );

    // partial burn: a split sends the burned part to the burn and keeps the change, so the
    // burn, with no outputs, is the only terminal op and the change of the split is not spent
    let utxos = wlt_2.list_unspent_outpoints();
    let (consignment, _) = wlt_2.burn_ifa(contract_id, utxos, Some(map! {OS_ASSET => 100}));
    let burn = last_opid(&consignment);
    let burn_transition = known_transition(&consignment, burn);
    assert_eq!(burn_transition.transition_type, TS_BURN);
    assert!(burn_transition.assignments.is_empty());
    let burned = burn_transition
        .inputs
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let [split] = burned
        .iter()
        .map(|opout| opout.op)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()[..]
    else {
        panic!("one split expected")
    };
    let split_opouts = transition_opouts(&consignment, split);
    assert_eq!(split_opouts.len(), 2, "burned part and change");
    let spent = consignment.spent_opouts();
    assert_eq!(consignment.terminal_ops(), bset![burn]);
    assert!(burned.is_subset(&spent));
    let [change] = split_opouts
        .difference(&burned)
        .copied()
        .collect::<Vec<_>>()[..]
    else {
        panic!("one change output expected")
    };
    assert!(!spent.contains(&change));

    // full burn: its inputs are spent, and it is a terminal op with no outputs
    let utxos = wlt_2.list_unspent_outpoints();
    let (consignment, _) = wlt_2.burn_ifa(contract_id, utxos, None);
    let burn = last_opid(&consignment);
    let burn_transition = known_transition(&consignment, burn);
    assert_eq!(burn_transition.transition_type, TS_BURN);
    assert!(burn_transition.assignments.is_empty());
    let spent = consignment.spent_opouts();
    assert_eq!(consignment.terminal_ops(), bset![burn]);
    assert!(
        burn_transition
            .inputs
            .iter()
            .all(|input| spent.contains(input))
    );
}

#[test]
fn spent_opouts_with_concealed_spender() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id_1 = wlt_1.issue_nia(600, None);
    let schema_id_1 = wlt_1.schema_id(contract_id_1);
    let contract_id_2 = wlt_1.issue_nia(800, None);
    let schema_id_2 = wlt_1.schema_id(contract_id_2);

    // two allocations of contract 1 and one of contract 2 on the same UTXO
    let utxo = wlt_2.get_utxo(None);
    mine(false);
    let invoice = wlt_2.invoice(
        contract_id_1,
        schema_id_1,
        100,
        InvoiceType::Blinded(Some(utxo)),
    );
    let (consignment, _) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);
    let t_a = last_opid(&consignment);
    let invoice = wlt_2.invoice(
        contract_id_1,
        schema_id_1,
        200,
        InvoiceType::Blinded(Some(utxo)),
    );
    let (consignment, _) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);
    let t_b = last_opid(&consignment);
    let invoice = wlt_2.invoice(
        contract_id_2,
        schema_id_2,
        550,
        InvoiceType::Blinded(Some(utxo)),
    );
    wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);

    // moving contract 2 moves both allocations of contract 1 too, each by its own transition
    wlt_2.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id_2,
        500,
        1000,
        None,
    );
    let (consignment, _) = wlt_2.send(
        &mut wlt_1,
        TransferType::Blinded,
        contract_id_1,
        20,
        1000,
        None,
    );
    // the bundle moving both allocations off the UTXO, one transition each
    let moving = &consignment
        .bundles
        .iter()
        .find(|wb| wb.bundle.known_transitions.len() == 2)
        .unwrap()
        .bundle;
    let spender_of = |op: OpId| {
        moving
            .input_map
            .iter()
            .find(|(opout, _)| opout.op == op)
            .map(|(opout, opid)| (*opout, *opid))
            .unwrap()
    };
    let (_, e_a) = spender_of(t_a);
    let (t_b_spent, e_b) = spender_of(t_b);
    assert_ne!(e_a, e_b);

    // asking for e_a and t_b only leaves e_b, the spender of t_b, concealed in its bundle
    let (partial, _) = wlt_2
        .stock()
        .transfer(contract_id_1, [], [], [e_a, t_b], None, None)
        .unwrap();
    let bundle_e = partial
        .bundles
        .iter()
        .map(|wb| &wb.bundle)
        .find(|b| b.known_transitions_contain_opid(&e_a))
        .unwrap();
    assert!(!bundle_e.known_transitions_contain_opid(&e_b));
    assert_eq!(bundle_e.input_map.get(&t_b_spent), Some(&e_b));

    // the output of t_b is spent although its spender is concealed, so t_b is not terminal
    assert!(partial.spent_opouts().contains(&t_b_spent));
    let terminal_ops = partial.terminal_ops();
    assert!(!terminal_ops.contains(&t_b));
    assert!(terminal_ops.contains(&e_a));
}

#[test]
fn assignments_to_across_bundles() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_4 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(600, None);
    let schema_id = wlt_1.schema_id(contract_id);

    // bundle 1: blinded to wlt_2, whose stock reveals the seal to an explicit txid
    let utxo_2 = wlt_2.get_utxo(None);
    let invoice = wlt_2.invoice(
        contract_id,
        schema_id,
        100,
        InvoiceType::Blinded(Some(utxo_2)),
    );
    let Beneficiary::BlindedSeal(secret_2) = invoice.beneficiary.into_inner() else {
        unreachable!()
    };
    let (_, tx_1) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);
    let witness_1 = txid_bp_to_bitcoin(tx_1.txid());

    // bundle 2: witness vout to wlt_3, a witness-relative seal
    let invoice = wlt_3.invoice(contract_id, schema_id, 60, InvoiceType::Witness);
    let (consignment, tx_2) =
        wlt_2.send_to_invoice(&mut wlt_3, invoice.clone(), Some(1000), None, None);
    let witness_2 = txid_bp_to_bitcoin(tx_2.txid());
    let [received] = invoice_assignments(&consignment, &invoice)[..] else {
        panic!("one assignment to wlt_3 expected")
    };
    let BuilderSeal::Revealed(seal_3) = received.seal else {
        panic!("a witness vout seal is revealed")
    };
    let outpoint_3 = seal_3.to_output_seal_or_default(witness_2).to_outpoint();

    // bundle 3: spam to wlt_4, the same blinded seal repeated
    let utxo_4 = wlt_4.get_utxo(None);
    let secret_4 = wlt_4.get_secret_seal(Some(utxo_4), None);
    let pieces = 10;
    let utxos = wlt_3.list_unspent_outpoints();
    let (consignment, tx_3) = wlt_3.send_spam(contract_id, utxos, secret_4, pieces);
    let witness_3 = txid_bp_to_bitcoin(tx_3.txid());
    assert_eq!(consignment.bundles.len(), 3);

    let found = consignment.assignments_to(&bset![secret_2, secret_4], &bset![utxo_2, outpoint_3]);
    assert_eq!(found.len(), 2 + pieces as usize);

    // the explicit-txid seal matches both its secret and its outpoint, and is returned once
    let [hit_2] = found
        .iter()
        .filter(|m| m.witness_id == Some(witness_1))
        .collect::<Vec<_>>()[..]
    else {
        panic!("one assignment to wlt_2 expected")
    };
    let BuilderSeal::Revealed(seal_2) = hit_2.seal else {
        panic!("wlt_2 revealed its seal")
    };
    assert_eq!(seal_2.to_output_seal().unwrap().to_outpoint(), utxo_2);
    assert_eq!(hit_2.seal.to_secret_seal(), secret_2);

    // the witness-relative seal is resolved against its own bundle's witness
    let [hit_3] = found
        .iter()
        .filter(|m| m.witness_id == Some(witness_2))
        .collect::<Vec<_>>()[..]
    else {
        panic!("one assignment to wlt_3 expected")
    };
    assert_eq!(hit_3.seal, BuilderSeal::Revealed(seal_3));
    assert!(seal_3.to_output_seal().is_none());

    // every one of the repeated spam assignments
    let spam = found
        .iter()
        .filter(|m| m.witness_id == Some(witness_3))
        .collect::<Vec<_>>();
    assert_eq!(spam.len(), pieces as usize);
    assert!(
        spam.iter()
            .all(|m| m.seal == BuilderSeal::Concealed(secret_4))
    );
    assert_eq!(
        spam.iter().map(|m| m.opout).collect::<BTreeSet<_>>().len(),
        pieces as usize
    );

    // and the spam lands on the receiver's UTXO once accepted
    wlt_4.accept_transfer(consignment, None);
    let assignments = wlt_4.contract_assignments_for(contract_id, [utxo_4]);
    let at_utxo = assignments
        .iter()
        .find(|(seal, _)| seal.to_outpoint() == utxo_4)
        .map(|(_, opouts)| opouts.len());
    assert_eq!(at_utxo, Some(pieces as usize));
}

#[test]
fn blinded_receive_reveals_seal() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_2 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(600, None);
    let schema_id = wlt_1.schema_id(contract_id);

    let utxo = wlt_2.get_utxo(None);
    let invoice = wlt_2.invoice(
        contract_id,
        schema_id,
        100,
        InvoiceType::Blinded(Some(utxo)),
    );
    let Beneficiary::BlindedSeal(secret) = invoice.beneficiary.into_inner() else {
        unreachable!()
    };
    let (consignment, _) = wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);

    // the sender only knows the seal concealed
    let [sent] = consignment.assignments_to(&bset![secret], &bset![])[..] else {
        panic!("one assignment to the secret seal expected")
    };
    assert_eq!(sent.seal, BuilderSeal::Concealed(secret));

    // the receiver stored it as an allocation on its UTXO
    let assignments = wlt_2.contract_assignments_for(contract_id, [utxo]);
    let stored = assignments
        .iter()
        .find(|(seal, _)| seal.to_outpoint() == utxo)
        .map(|(_, opouts)| opouts)
        .expect("the allocation is on the receiver's UTXO");
    assert_eq!(stored.len(), 1);
    assert!(matches!(
        stored.get(&sent.opout),
        Some(AllocatedState::Amount(amt)) if amt.as_u64() == 100
    ));

    // and composes it revealed from then on
    let consignment = wlt_2.consign_transfer(contract_id, [], [], [sent.opout.op], None, None);
    let [stored] = consignment.assignments_to(&bset![], &bset![utxo])[..] else {
        panic!("one assignment to the receiver's UTXO expected")
    };
    assert_eq!(stored.opout, sent.opout);
    assert!(stored.seal.is_revealed());
    assert_eq!(stored.seal.to_secret_seal(), secret);
}

/// PSBT spending `utxos` with an opret commitment output, along with its BTC change vout.
fn opret_psbt(wlt: &mut BpTestWallet, utxos: &[Outpoint]) -> (BpPsbt, u32) {
    let (mut psbt, psbt_meta) = wlt.construct_psbt(utxos.to_vec(), vec![], None);
    let change_script = psbt
        .output(psbt_meta.change_vout.unwrap().to_u32() as usize)
        .unwrap()
        .script
        .clone();
    psbt.construct_output_expect(ScriptPubkey::op_return(&[]), Sats::ZERO)
        .set_opret_host();
    psbt.sort_outputs_by(|output| !output.is_opret_host())
        .unwrap();
    let change_vout = psbt
        .outputs()
        .find(|o| o.script == change_script)
        .unwrap()
        .vout()
        .to_u32();
    (psbt, change_vout)
}

/// Spend every allocation of `contract_id` on `utxos` with one transition that pays each
/// `(seal, amount)` in `dests`, where seals may repeat, and sends the rest to the BTC change output.
fn send_to_seals(
    wlt: &mut BpTestWallet,
    contract_id: ContractId,
    utxos: &[Outpoint],
    dests: &[(SecretSeal, u64)],
) -> (Transfer, Tx) {
    let inputs = wlt
        .contract_assignments_for(contract_id, utxos.iter().copied())
        .into_values()
        .flatten()
        .collect::<Vec<_>>();
    send_inputs_to_seals(wlt, contract_id, utxos, &inputs, dests)
}

/// Spend `utxos` as [`send_to_seals`] does, but transitioning only the `inputs` allocations of
/// `contract_id`: allocations on `utxos` left out of `inputs` get burned.
fn send_inputs_to_seals(
    wlt: &mut BpTestWallet,
    contract_id: ContractId,
    utxos: &[Outpoint],
    inputs: &[(Opout, AllocatedState)],
    dests: &[(SecretSeal, u64)],
) -> (Transfer, Tx) {
    let (mut psbt, change_vout) = opret_psbt(wlt, utxos);
    let transition_type = wlt
        .stock()
        .contract_data(contract_id)
        .unwrap()
        .rules
        .schema()
        .default_transition_for_assignment(&AssignmentType::ASSET);
    let mut builder = wlt
        .stock()
        .transition_builder_raw(contract_id, transition_type)
        .unwrap();
    let mut available = 0;
    for (opout, state) in inputs {
        if let AllocatedState::Amount(amt) = state {
            available += amt.as_u64();
        }
        builder = builder.add_input(*opout, state.clone()).unwrap();
    }
    for (seal, amt) in dests {
        builder = builder
            .add_fungible_state_raw(AssignmentType::ASSET, BuilderSeal::Concealed(*seal), *amt)
            .unwrap();
    }
    let change = available - dests.iter().map(|(_, amt)| amt).sum::<u64>();
    if change > 0 {
        builder = builder
            .add_fungible_state_raw(
                AssignmentType::ASSET,
                GraphSeal::with_blinded_vout(change_vout, rand::random()),
                change,
            )
            .unwrap();
    }

    psbt.push_rgb_transition(builder.complete_transition().unwrap())
        .unwrap();
    psbt.set_rgb_close_method(CloseMethod::OpretFirst);
    psbt.set_as_unmodifiable();
    let fascia = psbt.rgb_commit().unwrap();
    let tx = wlt.sign_finalize_extract(&mut psbt);
    wlt.broadcast_tx(&tx);
    let beneficiaries = dests
        .iter()
        .map(|(seal, _)| *seal)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(BuilderSeal::Concealed)
        .collect();
    let mut consignments = wlt.create_consignments(
        bmap! { contract_id => beneficiaries },
        tx.txid(),
        &fascia,
        None,
    );
    wlt.consume_fascia(fascia, tx.txid());
    wlt.mine_tx(&txid_bp_to_bitcoin(tx.txid()), false);
    (consignments.remove(&contract_id).unwrap(), tx)
}

/// A sender who knows one blinded seal of the victim's UTXO can pile 255 spam allocations onto
/// it with a single transfer. Together with the allocation the victim already holds there, the
/// UTXO then carries 256 allocations, which the victim's wallet must spend in one transition: this
/// only works because `TransitionBuilder` accepts as many inputs as consensus does.
#[test]
fn spam_allocations_on_utxo() {
    initialize();

    let mut wlt_1 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut victim = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut attacker = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let contract_id = wlt_1.issue_nia(1000, None);
    let schema_id = wlt_1.schema_id(contract_id);

    // the victim owns an allocation on its UTXO and the attacker some of the same asset
    let victim_utxo = victim.get_utxo(None);
    wlt_1.send(
        &mut victim,
        InvoiceType::Blinded(Some(victim_utxo)),
        contract_id,
        100,
        1000,
        None,
    );
    wlt_1.send(
        &mut attacker,
        InvoiceType::Witness,
        contract_id,
        500,
        1000,
        None,
    );

    // the victim hands out a blinded invoice on the same UTXO
    let invoice = victim.invoice(
        contract_id,
        schema_id,
        1,
        InvoiceType::Blinded(Some(victim_utxo)),
    );
    let Beneficiary::BlindedSeal(secret_seal) = invoice.beneficiary.into_inner() else {
        unreachable!()
    };

    // the attacker pays it with 255 assignments of 1 to that one seal in a single transition
    let spam_count = 255;
    let attacker_utxos = attacker
        .contract_fungible_allocations(contract_id, false)
        .iter()
        .map(|a| a.seal.to_outpoint())
        .collect::<Vec<_>>();
    let (consignment, _) = send_to_seals(
        &mut attacker,
        contract_id,
        &attacker_utxos,
        &vec![(secret_seal, 1); spam_count],
    );
    victim.accept_transfer(consignment, None);

    let victim_opouts = victim
        .contract_assignments_for(contract_id, [victim_utxo])
        .into_values()
        .map(|assigns| assigns.len())
        .sum::<usize>();
    assert_eq!(victim_opouts, spam_count + 1);
    assert_eq!(
        victim.get_contract_balance(contract_id),
        100 + spam_count as u64
    );

    // the victim's wallet spends all 256 opouts on the UTXO in one transition
    let invoice = wlt_3.invoice(contract_id, schema_id, 10, InvoiceType::Witness);
    victim.send_to_invoice(&mut wlt_3, invoice, None, None, None);
    wlt_3.check_allocations(contract_id, schema_id, vec![10], false);
    victim.check_allocations(
        contract_id,
        schema_id,
        vec![100 + spam_count as u64 - 10],
        false,
    );
}

/// Past the consensus limit the issue remains: once a UTXO carries more than u16 allocations of
/// one contract, they can't all be spent, since a witness has a single bundle per contract and its
/// input map is capped at u16 however the inputs are split across transitions. Spending the UTXO
/// then means leaving some allocations out, which burns them.
#[test]
fn spam_allocations_over_consensus_limit() {
    initialize();

    let mut attacker = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut victim = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);
    let mut wlt_3 = BpTestWallet::with_descriptor(&DescriptorType::Wpkh);

    let spam_count = u16::MAX as u64;
    let utxo_1 = attacker.get_utxo(None);
    let utxo_2 = attacker.get_utxo(None);
    let asset_info = AssetInfo::default_nia(vec![100, spam_count]);
    let contract_id =
        attacker.issue_with_info(asset_info, vec![Some(utxo_1), Some(utxo_2)], None, None);
    let schema_id = attacker.schema_id(contract_id);

    // the victim gets an allocation on its UTXO, then the attacker reuses the same blinded seal to
    // fill a whole assignment list with spam
    let victim_utxo = victim.get_utxo(None);
    let secret_seal = victim.get_secret_seal(Some(victim_utxo), None);
    let (consignment, _) =
        send_to_seals(&mut attacker, contract_id, &[utxo_1], &[(secret_seal, 100)]);
    victim.accept_transfer(consignment, None);
    let (consignment, _) = send_to_seals(
        &mut attacker,
        contract_id,
        &[utxo_2],
        &vec![(secret_seal, 1); spam_count as usize],
    );
    victim.accept_transfer(consignment, None);

    let opouts = victim
        .contract_assignments_for(contract_id, [victim_utxo])
        .into_values()
        .flatten()
        .collect::<Vec<_>>();
    assert_eq!(opouts.len(), spam_count as usize + 1);
    assert_eq!(victim.get_contract_balance(contract_id), 100 + spam_count);

    // the victim's wallet can't fit them in one transition
    let invoice = wlt_3.invoice(contract_id, schema_id, 10, InvoiceType::Witness);
    let err = victim
        .wallet
        .pay::<PropKey, Output>(&invoice, TransferParams::with(DEFAULT_FEE_ABS, 2000), None)
        .unwrap_err();
    assert!(
        matches!(
            err,
            rgb::PayError::Composition(rgb::CompositionError::Builder(
                rgb::contract::BuilderError::Confinement(_)
            ))
        ),
        "{err:?}"
    );

    // nor in one bundle by splitting them across transitions
    let (mut psbt, change_vout) = opret_psbt(&mut victim, &[victim_utxo]);
    let transition_type = victim
        .stock()
        .contract_data(contract_id)
        .unwrap()
        .rules
        .schema()
        .default_transition_for_assignment(&AssignmentType::ASSET);
    for chunk in opouts.chunks(opouts.len().div_ceil(2)) {
        let mut builder = victim
            .stock()
            .transition_builder_raw(contract_id, transition_type)
            .unwrap();
        let mut sum = 0;
        for (opout, state) in chunk {
            if let AllocatedState::Amount(amt) = state {
                sum += amt.as_u64();
            }
            builder = builder.add_input(*opout, state.clone()).unwrap();
        }
        let transition = builder
            .add_fungible_state_raw(
                AssignmentType::ASSET,
                GraphSeal::with_blinded_vout(change_vout, rand::random()),
                sum,
            )
            .unwrap()
            .complete_transition()
            .unwrap();
        psbt.push_rgb_transition(transition).unwrap();
    }
    psbt.set_rgb_close_method(CloseMethod::OpretFirst);
    psbt.set_as_unmodifiable();
    let err = psbt.rgb_commit().unwrap_err();
    assert!(
        matches!(
            err,
            psrgbt::CommitError::Rgb(psrgbt::RgbPsbtError::InvalidInputsNumber(n))
                if n == opouts.len()
        ),
        "{err:?}"
    );

    // the UTXO can only be spent by leaving an allocation out, burning it
    let ((_, burnt), inputs) = opouts.split_last().unwrap();
    let AllocatedState::Amount(burnt) = burnt else {
        unreachable!()
    };
    let wlt_3_seal = wlt_3.get_secret_seal(None, None);
    let (consignment, _) = send_inputs_to_seals(
        &mut victim,
        contract_id,
        &[victim_utxo],
        inputs,
        &[(wlt_3_seal, 10)],
    );
    wlt_3.accept_transfer(consignment, None);
    wlt_3.check_allocations(contract_id, schema_id, vec![10], false);
    victim.sync();
    victim.check_allocations(
        contract_id,
        schema_id,
        vec![100 + spam_count - 10 - burnt.as_u64()],
        false,
    );
}

/// Sender-side guard against the coinbase / null-outpoint double-spend. A seal on the null outpoint
/// (all-zero txid, vout `0xFFFFFFFF`) is not a UTXO and can never be closed (validation rejects
/// spending it, see `tests/validation.rs::validate_consignment_null_seal_spent_fail`), so assigning
/// state to it would lose that state. The contract/transition builder must reject it up front,
/// before anything is signed.
#[test]
fn builder_rejects_null_seal() {
    let null_outpoint = Outpoint::from_str(&format!("{}:{}", "0".repeat(64), u32::MAX)).unwrap();
    let null_seal = get_builder_seal(null_outpoint, Some(777));

    let asset_info = AssetInfo::default_nia(vec![600]);
    let builder = ContractBuilder::with(
        Identity::default(),
        asset_info.schema_rules(),
        ChainNet::BitcoinRegtest,
    );
    let res = builder.add_fungible_state("assetOwner", null_seal, 600u64);
    assert!(matches!(res, Err(BuilderError::NullSeal)));
}

#[serial]
#[test]
fn reorg_restored_witness_revalidates_every_bundle() {
    initialize();
    connect_reorg_nodes();

    let mut wlt_1 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);
    let mut wlt_2 = BpTestWallet::with(&DescriptorType::Wpkh, Some(INSTANCE_2), true);

    // wlt_2 issues 2 assets on the same UTXO
    let asset_schema = AssetSchema::Nia;
    let amt_1 = 600;
    let amt_2 = 300;
    let utxo = wlt_2.get_utxo(None);
    let contract_id_1 = wlt_2.issue_nia(amt_1, Some(&utxo));
    let contract_id_2 = wlt_2.issue_nia(amt_2, Some(&utxo));
    let schema_id = wlt_2.schema_id(contract_id_1);

    // create the seal utxos while the reorg nodes are still connected, so
    // they exist on both chains
    let utxo_1_1 = wlt_1.get_utxo(None);
    let utxo_2_1 = wlt_2.get_utxo(None);
    mine_custom(false, INSTANCE_2, 6);
    disconnect_reorg_nodes();

    // W: mined on instance 2 only. wlt_2 spends asset 1, automatically moving
    // asset 2, so W anchors one bundle per contract
    let amt_sent = 400;
    let invoice = wlt_1.invoice(
        contract_id_1,
        schema_id,
        amt_sent,
        InvoiceType::Blinded(Some(utxo_1_1)),
    );
    let (_, tx_w) = wlt_2.send_to_invoice(&mut wlt_1, invoice, Some(1000), None, None);
    wlt_2.check_allocations(contract_id_1, asset_schema, vec![amt_1 - amt_sent], false);
    wlt_2.check_allocations(contract_id_2, asset_schema, vec![amt_2], false);

    // reorg: W disappears, so both its bundles become invalid and the issued
    // allocations are back
    wlt_1.switch_to_instance(INSTANCE_3);
    wlt_2.switch_to_instance(INSTANCE_3);
    let txid_w = txid_bp_to_bitcoin(tx_w.txid());
    assert_eq!(wlt_2.get_witness_ord(&txid_w), WitnessOrd::Archived);
    wlt_2.check_allocations(contract_id_1, asset_schema, vec![amt_1], false);
    wlt_2.check_allocations(contract_id_2, asset_schema, vec![amt_2], false);

    // W gets mined on instance 3 as well
    broadcast_tx_and_mine(&tx_w, INSTANCE_3);
    wlt_1.sync_and_update_witnesses(None);
    wlt_1.check_allocations(contract_id_1, asset_schema, vec![amt_sent], false);

    // before wlt_2 updates its witnesses, wlt_1 pays it back part of asset 1:
    // the consignment carries W, but only asset 1's bundle of it
    let amt_back = 100;
    let invoice = wlt_2.invoice(
        contract_id_1,
        schema_id,
        amt_back,
        InvoiceType::Blinded(Some(utxo_2_1)),
    );
    wlt_1.send_to_invoice(&mut wlt_2, invoice, Some(1000), None, None);

    // accepting the consignment has already restored W's ord, so updating
    // witnesses detects no ord change: every bundle W anchors, asset 2's
    // included, must have been revalidated already
    wlt_2.sync_and_update_witnesses(None);
    wlt_2.check_allocations(
        contract_id_1,
        asset_schema,
        vec![amt_1 - amt_sent, amt_back],
        false,
    );
    wlt_2.check_allocations(contract_id_2, asset_schema, vec![amt_2], false);
}
