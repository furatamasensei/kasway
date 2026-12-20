import 'dart:convert';
import 'dart:io';

import 'package:cryptography/cryptography.dart';
import 'package:kasway_sdk/kasway_sdk.dart';
import 'package:test/test.dart';

Map<String, Object?> _loadFixture() {
  final file = File('../../docs-site/public/fixtures/kpr1-wallet-conformance-v1.json');
  return jsonDecode(file.readAsStringSync()) as Map<String, Object?>;
}

List<Map<String, Object?>> _asOutputList(Object? raw) {
  return (raw as List).map((item) => Map<String, Object?>.from(item as Map)).toList();
}

void main() {
  late Map<String, Object?> fixture;
  late Map<String, Object?> keys;
  late Map<String, Object?> validSection;
  late Map<String, Object?> validIntent;
  late String publicKeyPem;
  late String wrongPublicKeyPem;
  late String expectedHash;

  setUpAll(() {
    fixture = _loadFixture();
    keys = Map<String, Object?>.from(fixture['keys'] as Map);
    validSection = Map<String, Object?>.from(fixture['validIntent'] as Map);
    validIntent = Map<String, Object?>.from(validSection['intent'] as Map);
    publicKeyPem = keys['publicKeyPem'] as String;
    wrongPublicKeyPem = keys['wrongPublicKeyPem'] as String;
    expectedHash = validSection['expectedHash'] as String;
  });

  group('Canonical JSON & intent hash', () {
    test('matches unsigned and signed canonical JSON and SHA-256 hash', () {
      expect(
        canonicalizeJson(unsignedIntent(validIntent)),
        validSection['unsignedCanonicalJson'],
      );
      expect(
        canonicalizeJson(validIntent),
        validSection['signedCanonicalJson'],
      );
      expect(computeIntentHash(validIntent), expectedHash);
    });

    test('tampered amount produces expected tampered hash', () {
      final examples = (fixture['signatureVerificationExamples'] as List)
          .cast<Map<String, Object?>>();
      final tamperedCase = examples.firstWhere(
        (e) => e['name'] == 'tampered_amount_after_signing',
      );
      final tampered = Map<String, Object?>.from(validIntent)
        ..[tamperedCase['tamperedField'] as String] = tamperedCase['tamperedValue'];

      expect(computeIntentHash(tampered), tamperedCase['expectedTamperedHash']);
    });
  });

  group('Ed25519 signature verification', () {
    test('validates signature fixture examples', () async {
      final validSig = await verifyIntentSignature(
        validIntent,
        publicKeyPemOrBase64: publicKeyPem,
        expectedKeyId: keys['keyId'] as String,
      );
      expect(validSig, isTrue);

      final wrongKey = await verifyIntentSignature(
        validIntent,
        publicKeyPemOrBase64: wrongPublicKeyPem,
      );
      expect(wrongKey, isFalse);

      final tampered = Map<String, Object?>.from(validIntent)
        ..['amountSompi'] = '100000001';
      final tamperedSig = await verifyIntentSignature(
        tampered,
        publicKeyPemOrBase64: publicKeyPem,
      );
      expect(tamperedSig, isFalse);
    });

    test('rejects malformed keys and signatures', () async {
      expect(decodeEd25519PublicKey('not-valid-base64!!!'), isNull);
      expect(
        await verifyEd25519Payload(
          canonicalPayload: '{}',
          signatureBase64: 'AAAA',
          publicKeyPemOrBase64: publicKeyPem,
        ),
        isFalse,
      );
    });
  });

  group('QR URI parser', () {
    test('parses valid kaspa-payment:v1 URI', () {
      final result = parseKpr1PaymentUri(
        validSection['qrUri'] as String,
        expectedNetwork: 'tn10',
        nowSeconds: 1780310000,
      );
      expect(result.isValid, isTrue);
      expect(result.request!.intentHash, expectedHash);
      expect(result.request!.network, 'tn10');
      expect(result.request!.expiresUnix, 1780315200);
      expect(result.request!.requestUrl.scheme, 'https');
    });

    test('rejects all fixture negative QR cases', () {
      final negatives = (fixture['qrParserNegativeCases'] as List)
          .cast<Map<String, Object?>>();
      for (final testCase in negatives) {
        final result = parseKpr1PaymentUri(
          testCase['uri'] as String,
          expectedNetwork: 'tn10',
          nowSeconds: 1780310000,
        );
        expect(result.isValid, isFalse, reason: testCase['name'] as String);
        expect(
          result.reason,
          testCase['expectedFailureReason'],
          reason: testCase['name'] as String,
        );
      }
    });
  });

  group('Output & template verification', () {
    final defaultOutputs = <Map<String, Object?>>[];
    late String defaultScriptHash;

    setUp(() {
      final template = validIntent['template'] as Map<String, Object?>;
      defaultScriptHash = template['scriptHash'] as String;
      defaultOutputs
        ..clear()
        ..addAll(_asOutputList(validIntent['outputs']));
    });

    test('accepts all valid output examples from fixture', () {
      final examples = (fixture['validOutputExamples'] as List)
          .cast<Map<String, Object?>>();
      for (final example in examples) {
        final intentOutputs = example.containsKey('intentOutputs')
            ? _asOutputList(example['intentOutputs'])
            : defaultOutputs;
        final result = verifyKpr1Outputs(
          expectedScriptHash: defaultScriptHash,
          observedScriptHash: example['scriptHash'] as String,
          intentOutputs: intentOutputs,
          observedOutputs: _asOutputList(example['outputs']),
        );
        expect(result.isValid, isTrue, reason: example['name'] as String);
      }
    });

    test('rejects all invalid output examples from fixture', () {
      final examples = (fixture['invalidOutputExamples'] as List)
          .cast<Map<String, Object?>>();
      for (final example in examples) {
        final intentOutputs = example.containsKey('intentOutputs')
            ? _asOutputList(example['intentOutputs'])
            : defaultOutputs;
        final result = verifyKpr1Outputs(
          expectedScriptHash: defaultScriptHash,
          observedScriptHash: example['scriptHash'] as String,
          intentOutputs: intentOutputs,
          observedOutputs: _asOutputList(example['outputs']),
        );
        expect(result.isValid, isFalse, reason: example['name'] as String);
        expect(
          result.reason,
          example['expectedFailureReason'],
          reason: example['name'] as String,
        );
      }
    });
  });

  group('Full intent verification', () {
    test('accepts valid signed intent before expiry', () async {
      final template = validIntent['template'] as Map<String, Object?>;
      final result = await verifyKpr1Intent(
        validIntent,
        publicKeyPemOrBase64: publicKeyPem,
        expectedKeyId: keys['keyId'] as String,
        expectedHash: expectedHash,
        expectedNetwork: 'tn10',
        expectedAsset: 'KAS',
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
        observedScriptHash: template['scriptHash'] as String,
        observedOutputs: _asOutputList(validIntent['outputs']),
      );
      expect(result.isValid, isTrue);
    });

    test('rejects expired intent, wrong network/asset, and hash mismatch', () async {
      final expired = await verifyKpr1Intent(
        validIntent,
        publicKeyPemOrBase64: publicKeyPem,
        now: DateTime.parse('2026-06-01T12:00:00.000Z'),
      );
      expect(expired.isValid, isFalse);
      expect(expired.reason, 'intent_expired');

      final wrongNetwork = await verifyKpr1Intent(
        validIntent,
        publicKeyPemOrBase64: publicKeyPem,
        expectedNetwork: 'mainnet',
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
      );
      expect(wrongNetwork.isValid, isFalse);
      expect(wrongNetwork.reason, 'network_or_asset_mismatch');

      final wrongHash = await verifyKpr1Intent(
        validIntent,
        publicKeyPemOrBase64: publicKeyPem,
        expectedHash: '0' * 64,
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
      );
      expect(wrongHash.isValid, isFalse);
      expect(wrongHash.reason, 'hash_mismatch');
    });

    test('matches duplicate required outputs 1-to-1', () {
      const scriptHash =
          'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';
      const dupOutput = <String, Object?>{
        'role': 'split',
        'address': 'kaspatest:qsplit0000000000000000000000000000000000000000',
        'amountSompi': '50000000',
      };

      final onlyOne = verifyKpr1Outputs(
        expectedScriptHash: scriptHash,
        observedScriptHash: scriptHash,
        intentOutputs: [dupOutput, dupOutput],
        observedOutputs: [dupOutput],
      );
      expect(onlyOne.isValid, isFalse);
      expect(onlyOne.reason, 'missing_required_split_output');

      final both = verifyKpr1Outputs(
        expectedScriptHash: scriptHash,
        observedScriptHash: scriptHash,
        intentOutputs: [dupOutput, dupOutput],
        observedOutputs: [dupOutput, dupOutput],
      );
      expect(both.isValid, isTrue);
    });

    test('fails closed when only one of observedScriptHash or observedOutputs is passed', () async {
      final template = validIntent['template'] as Map<String, Object?>;

      final missingScriptHash = await verifyKpr1Intent(
        validIntent,
        publicKeyPemOrBase64: publicKeyPem,
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
        observedOutputs: _asOutputList(validIntent['outputs']),
      );
      expect(missingScriptHash.isValid, isFalse);
      expect(missingScriptHash.reason, 'script_hash_mismatch');

      final missingOutputs = await verifyKpr1Intent(
        validIntent,
        publicKeyPemOrBase64: publicKeyPem,
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
        observedScriptHash: template['scriptHash'] as String,
      );
      expect(missingOutputs.isValid, isFalse);
      expect(missingOutputs.reason, 'missing_full_output_data');
    });

    test('rejects intents where sum of outputs does not equal amountSompi', () async {
      final badSum = Map<String, Object?>.from(validIntent)
        ..['amountSompi'] = '100000001';
      badSum.remove('signature');

      // Resign with a fresh key pair so signature check passes and amount sum check runs.
      final algorithm = Ed25519();
      final keyPair = await algorithm.newKeyPair();
      final pubKey = await keyPair.extractPublicKey();
      final sig = await algorithm.sign(
        utf8.encode(canonicalizeJson(badSum)),
        keyPair: keyPair,
      );
      badSum['signature'] = {
        'alg': 'ed25519',
        'keyId': 'test-key',
        'value': base64Encode(sig.bytes),
      };

      final result = await verifyKpr1Intent(
        badSum,
        publicKeyPemOrBase64: base64Encode(pubKey.bytes),
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
      );
      expect(result.isValid, isFalse);
      expect(result.reason, 'amount_mismatch');
    });
  });

  group('Live pending_finalize intent & finalization receipt', () {
    Future<(Map<String, Object?>, String)> signDoc(
      Map<String, Object?> doc, {
      String keyId = 'live-test-key',
    }) async {
      final algorithm = Ed25519();
      final keyPair = await algorithm.newKeyPair();
      final pubKey = await keyPair.extractPublicKey();
      final signed = Map<String, Object?>.from(doc)..remove('signature');
      final sig = await algorithm.sign(
        utf8.encode(canonicalizeJson(signed)),
        keyPair: keyPair,
      );
      signed['signature'] = {
        'alg': 'ed25519',
        'keyId': keyId,
        'value': base64Encode(sig.bytes),
      };
      return (signed, base64Encode(pubKey.bytes));
    }

    test('accepts live pending_finalize intent without scriptHash', () async {
      final liveDoc = Map<String, Object?>.from(validIntent)
        ..['template'] = {
          'id': 'split_settlement',
          'version': 'v1',
          'kind': 'refund_window_covenant',
          'status': 'pending_finalize',
        }
        ..['expiryTs'] = 1780317000;
      final (signed, pubKey) = await signDoc(liveDoc);

      expect(isPendingFinalizeIntent(signed), isTrue);
      expect(isPendingFinalizeIntent(validIntent), isFalse);

      final result = await verifyKpr1Intent(
        signed,
        publicKeyPemOrBase64: pubKey,
        expectedKeyId: 'live-test-key',
        expectedHash: computeIntentHash(signed),
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
      );
      expect(result.isValid, isTrue);

      final withObserved = await verifyKpr1Intent(
        signed,
        publicKeyPemOrBase64: pubKey,
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
        observedScriptHash: 'a' * 64,
        observedOutputs: _asOutputList(validIntent['outputs']),
      );
      expect(withObserved.isValid, isFalse);
      expect(withObserved.reason, 'pending_finalize_requires_receipt');
    });

    test('verifies escrow_v2 and escrow_v3 finalization receipts and fails closed', () async {
      const refundAddr = 'kaspatest:qcustomerrefund00000000000000000000000000000000';
      final (v2Receipt, v2PubKey) = await signDoc({
        'covenantAddress': 'kaspatest:pcovenant000000000000000000000000000000000000',
        'amountSompi': '100000000',
        'expiryTs': 1780317000,
        'covenantState': 'awaiting_funding',
        'refundAddress': refundAddr,
        'protocol': {
          'version': 'escrow_v2',
          'redeemScript': 'deadbeef',
        },
      });

      final okV2 = await verifyFinalizationReceipt(
        v2Receipt,
        publicKeyPemOrBase64: v2PubKey,
        expectedKeyId: 'live-test-key',
        expectedRefundAddress: refundAddr,
        expectedAmountSompi: '100000000',
        expectedExpiryTs: 1780317000,
      );
      expect(okV2.isValid, isTrue);

      final wrongRefund = await verifyFinalizationReceipt(
        v2Receipt,
        publicKeyPemOrBase64: v2PubKey,
        expectedRefundAddress: 'kaspatest:qotherwallet0000000000000000000000000000000000',
      );
      expect(wrongRefund.isValid, isFalse);
      expect(wrongRefund.reason, 'refund_address_mismatch');

      final wrongAmount = await verifyFinalizationReceipt(
        v2Receipt,
        publicKeyPemOrBase64: v2PubKey,
        expectedRefundAddress: refundAddr,
        expectedAmountSompi: '99999999',
      );
      expect(wrongAmount.isValid, isFalse);
      expect(wrongAmount.reason, 'amount_mismatch');

      final (badV3, v3PubKey) = await signDoc({
        'covenantAddress': 'kaspatest:pcovenant000000000000000000000000000000000000',
        'amountSompi': '100000000',
        'expiryTs': 1780317000,
        'covenantState': 'awaiting_funding',
        'refundAddress': refundAddr,
        'protocol': {
          'version': 'escrow_v3',
          'redeemScript': 'deadbeef',
        },
      });
      final badV3Result = await verifyFinalizationReceipt(
        badV3,
        publicKeyPemOrBase64: v3PubKey,
        expectedRefundAddress: refundAddr,
      );
      expect(badV3Result.isValid, isFalse);
      expect(badV3Result.reason, 'invalid_protocol_metadata');
    });

    test('accepts direct_split intents and validates exact direct outputs', () async {
      final directDoc = Map<String, Object?>.from(validIntent)
        ..remove('refund')
        ..['template'] = {
          'id': 'split_settlement',
          'version': 'v1',
          'kind': 'direct_split',
          'status': 'ready',
        }
        ..['settlement'] = {'mode': 'direct'};
      final (signed, pubKey) = await signDoc(directDoc);

      expect(isDirectIntent(signed), isTrue);
      expect(isPendingFinalizeIntent(signed), isFalse);

      final ok = await verifyKpr1Intent(
        signed,
        publicKeyPemOrBase64: pubKey,
        expectedHash: computeIntentHash(signed),
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
        observedOutputs: _asOutputList(validIntent['outputs']),
      );
      expect(ok.isValid, isTrue);

      final missingFee = await verifyKpr1Intent(
        signed,
        publicKeyPemOrBase64: pubKey,
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
        observedOutputs: [_asOutputList(validIntent['outputs']).first],
      );
      expect(missingFee.isValid, isFalse);
      expect(missingFee.reason, 'missing_required_kasway_fee_output');

      final unexpectedScriptHash = await verifyKpr1Intent(
        signed,
        publicKeyPemOrBase64: pubKey,
        now: DateTime.parse('2026-06-01T11:00:00.000Z'),
        observedScriptHash: 'a' * 64,
        observedOutputs: _asOutputList(validIntent['outputs']),
      );
      expect(unexpectedScriptHash.isValid, isFalse);
      expect(unexpectedScriptHash.reason, 'script_hash_mismatch');
    });
  });
}
