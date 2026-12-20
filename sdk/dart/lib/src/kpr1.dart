import 'dart:convert';
import 'dart:typed_data';

import 'package:crypto/crypto.dart';
import 'package:cryptography/cryptography.dart';

/// RFC 8410 DER SubjectPublicKeyInfo header for a 32-byte Ed25519 public key.
const List<int> _ed25519SpkiHeader = [
  0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];

const String kpr1UriPrefix = 'kaspa-payment:v1?';

/// Result of verifying a KPR-1 QR URI, intent, or output list.
class Kpr1VerificationResult {
  const Kpr1VerificationResult.valid()
      : isValid = true,
        reason = null,
        message = null;

  const Kpr1VerificationResult.invalid(this.reason, [this.message])
      : isValid = false;

  final bool isValid;
  final String? reason;
  final String? message;

  @override
  String toString() =>
      isValid ? 'Kpr1VerificationResult(valid)' : 'Kpr1VerificationResult(invalid: $reason)';
}

/// Parsed fields from a `kaspa-payment:v1?...` QR URI.
class Kpr1PaymentRequest {
  const Kpr1PaymentRequest({
    required this.requestUrl,
    required this.intentHash,
    required this.network,
    this.expiresUnix,
    required this.rawUri,
  });

  final Uri requestUrl;
  final String intentHash;
  final String network;
  final int? expiresUnix;
  final String rawUri;
}

/// Result of [parseKpr1PaymentUri].
class Kpr1ParseResult {
  const Kpr1ParseResult.ok(this.request)
      : reason = null,
        message = null;

  const Kpr1ParseResult.err(this.reason, [this.message]) : request = null;

  final Kpr1PaymentRequest? request;
  final String? reason;
  final String? message;

  bool get isValid => request != null;
}

/// Parses and validates a `kaspa-payment:v1` QR URI.
///
/// Fails closed on unsupported schemes, missing/invalid hashes, non-HTTPS
/// request URLs, network mismatches, and expired hints.
Kpr1ParseResult parseKpr1PaymentUri(
  String rawUri, {
  String expectedNetwork = 'tn10',
  Set<String>? supportedNetworks,
  bool allowInsecureHttp = false,
  int? nowSeconds,
}) {
  final trimmed = rawUri.trim();
  if (!trimmed.startsWith(kpr1UriPrefix)) {
    return const Kpr1ParseResult.err(
      'unsupported_scheme',
      'URI must use the kaspa-payment:v1 scheme.',
    );
  }

  final queryPart = trimmed.substring(kpr1UriPrefix.length);
  final Map<String, String> params;
  try {
    params = Uri.splitQueryString(queryPart);
  } on FormatException {
    return const Kpr1ParseResult.err(
      'invalid_query',
      'Payment request query string could not be parsed.',
    );
  }

  final requestRaw = params['request']?.trim() ?? '';
  if (requestRaw.isEmpty) {
    return const Kpr1ParseResult.err(
      'missing_request_url',
      'Payment request URI is missing the request parameter.',
    );
  }

  final Uri requestUrl;
  try {
    requestUrl = Uri.parse(requestRaw);
  } on FormatException {
    return const Kpr1ParseResult.err(
      'invalid_request_url',
      'Payment request URL is malformed.',
    );
  }

  if (requestUrl.host.isEmpty ||
      (requestUrl.scheme != 'https' && !(allowInsecureHttp && requestUrl.scheme == 'http'))) {
    return const Kpr1ParseResult.err(
      'request_url_must_be_https',
      'Payment request URL must use https://.',
    );
  }

  final hash = params['hash']?.trim().toLowerCase() ?? '';
  if (hash.isEmpty) {
    return const Kpr1ParseResult.err(
      'missing_hash',
      'Payment request URI is missing the hash parameter.',
    );
  }
  if (!RegExp(r'^[0-9a-f]{64}$').hasMatch(hash)) {
    return const Kpr1ParseResult.err(
      'invalid_hash',
      'Payment request hash must be a 64-character hex SHA-256 digest.',
    );
  }

  final network = params['network']?.trim() ?? '';
  final allowedNetworks = supportedNetworks ?? {expectedNetwork};
  if (network.isEmpty || !allowedNetworks.contains(network)) {
    return Kpr1ParseResult.err(
      'unsupported_network',
      'Network "$network" is not supported.',
    );
  }

  int? expiresUnix;
  final expiresRaw = params['expires']?.trim();
  if (expiresRaw != null && expiresRaw.isNotEmpty) {
    expiresUnix = int.tryParse(expiresRaw);
    if (expiresUnix == null) {
      return const Kpr1ParseResult.err(
        'invalid_expiry',
        'Payment request expires hint must be a unix timestamp in seconds.',
      );
    }
    final now = nowSeconds ?? DateTime.now().millisecondsSinceEpoch ~/ 1000;
    if (expiresUnix <= now) {
      return const Kpr1ParseResult.err(
        'request_expired',
        'Payment request has expired.',
      );
    }
  }

  return Kpr1ParseResult.ok(
    Kpr1PaymentRequest(
      requestUrl: requestUrl,
      intentHash: hash,
      network: network,
      expiresUnix: expiresUnix,
      rawUri: trimmed,
    ),
  );
}

/// Serializes [value] as canonical UTF-8 JSON with object keys sorted
/// lexicographically at every depth and array order preserved.
String canonicalizeJson(Object? value) {
  final buffer = StringBuffer();
  _writeCanonical(value, buffer);
  return buffer.toString();
}

void _writeCanonical(Object? value, StringBuffer out) {
  if (value is Map) {
    final keys = value.keys.map((k) => k.toString()).toList()..sort();
    out.write('{');
    for (var i = 0; i < keys.length; i++) {
      if (i > 0) out.write(',');
      final key = keys[i];
      out.write(jsonEncode(key));
      out.write(':');
      _writeCanonical(value[key], out);
    }
    out.write('}');
    return;
  }
  if (value is List) {
    out.write('[');
    for (var i = 0; i < value.length; i++) {
      if (i > 0) out.write(',');
      _writeCanonical(value[i], out);
    }
    out.write(']');
    return;
  }
  out.write(jsonEncode(value));
}

/// Returns a copy of [intent] without the top-level `signature` field.
Map<String, Object?> unsignedIntent(Map<String, Object?> intent) {
  return Map<String, Object?>.from(intent)..remove('signature');
}

/// Computes the lowercase hex SHA-256 hash of the canonical JSON of [value].
String computeIntentHash(Object? value) {
  final canonical = canonicalizeJson(value);
  return sha256.convert(utf8.encode(canonical)).toString();
}

/// Extracts a 32-byte raw Ed25519 public key from either an SPKI PEM block
/// or a raw base64-encoded 32-byte key.
Uint8List? decodeEd25519PublicKey(String publicKeyPemOrBase64) {
  final stripped = publicKeyPemOrBase64
      .replaceAll('-----BEGIN PUBLIC KEY-----', '')
      .replaceAll('-----END PUBLIC KEY-----', '')
      .replaceAll(RegExp(r'\s+'), '');
  if (stripped.isEmpty) return null;

  Uint8List bytes;
  try {
    bytes = base64Decode(stripped);
  } on FormatException {
    return null;
  }

  if (bytes.length == 32) {
    return bytes;
  }
  if (bytes.length == _ed25519SpkiHeader.length + 32) {
    for (var i = 0; i < _ed25519SpkiHeader.length; i++) {
      if (bytes[i] != _ed25519SpkiHeader[i]) return null;
    }
    return Uint8List.fromList(bytes.sublist(_ed25519SpkiHeader.length));
  }
  return null;
}

/// Verifies an Ed25519 signature over a canonical UTF-8 payload string.
Future<bool> verifyEd25519Payload({
  required String canonicalPayload,
  required String signatureBase64,
  required String publicKeyPemOrBase64,
}) async {
  final keyBytes = decodeEd25519PublicKey(publicKeyPemOrBase64);
  if (keyBytes == null) return false;

  Uint8List signatureBytes;
  try {
    signatureBytes = base64Decode(signatureBase64.trim());
  } on FormatException {
    return false;
  }
  if (signatureBytes.length != 64) return false;

  final publicKey = SimplePublicKey(keyBytes, type: KeyPairType.ed25519);
  final signature = Signature(signatureBytes, publicKey: publicKey);
  return Ed25519().verify(utf8.encode(canonicalPayload), signature: signature);
}

/// Verifies the `signature` block on a signed KPR-1 [intent] map against
/// [publicKeyPemOrBase64].
Future<bool> verifyIntentSignature(
  Map<String, Object?> intent, {
  required String publicKeyPemOrBase64,
  String? expectedKeyId,
}) async {
  final sigBlock = intent['signature'];
  if (sigBlock is! Map) return false;
  if (sigBlock['alg'] != 'ed25519') return false;
  if (expectedKeyId != null && sigBlock['keyId'] != expectedKeyId) {
    return false;
  }
  final sigValue = sigBlock['value'];
  if (sigValue is! String || sigValue.isEmpty) return false;

  final payload = canonicalizeJson(unsignedIntent(intent));
  return verifyEd25519Payload(
    canonicalPayload: payload,
    signatureBase64: sigValue,
    publicKeyPemOrBase64: publicKeyPemOrBase64,
  );
}

/// Verifies that [observedOutputs] preserve every required output from
/// [intentOutputs] and that [observedScriptHash] matches [expectedScriptHash].
Kpr1VerificationResult verifyKpr1Outputs({
  required String expectedScriptHash,
  required String observedScriptHash,
  required List<Map<String, Object?>> intentOutputs,
  required List<Map<String, Object?>> observedOutputs,
}) {
  if (expectedScriptHash.trim().isEmpty ||
      observedScriptHash.trim().toLowerCase() != expectedScriptHash.trim().toLowerCase()) {
    return const Kpr1VerificationResult.invalid(
      'script_hash_mismatch',
      'Observed script hash does not match the signed intent template.',
    );
  }

  final matchedObserved = <int>{};
  for (final required in intentOutputs) {
    final role = required['role']?.toString() ?? 'unknown';
    final address = required['address']?.toString();
    final amountSompi = required['amountSompi']?.toString();

    int? matchIndex;
    for (var i = 0; i < observedOutputs.length; i++) {
      if (matchedObserved.contains(i)) continue;
      final candidate = observedOutputs[i];
      if (candidate['role']?.toString() == role &&
          candidate['address']?.toString() == address &&
          candidate['amountSompi']?.toString() == amountSompi) {
        matchIndex = i;
        break;
      }
    }

    if (matchIndex == null) {
      return Kpr1VerificationResult.invalid(
        'missing_required_${role}_output',
        'Missing or modified required output for role "$role".',
      );
    }
    matchedObserved.add(matchIndex);
  }

  return const Kpr1VerificationResult.valid();
}

/// Performs full pre-approval verification of a signed KPR-1 [intent].
///
/// Checks hash binding (if [expectedHash] is supplied), Ed25519 signature,
/// expiry, network and asset match, approved template, and required outputs
/// (when [observedOutputs] or [observedScriptHash] are supplied).
Future<Kpr1VerificationResult> verifyKpr1Intent(
  Map<String, Object?> intent, {
  required String publicKeyPemOrBase64,
  String? expectedKeyId,
  String? expectedHash,
  String expectedNetwork = 'tn10',
  String expectedAsset = 'KAS',
  Set<String> approvedTemplateIds = const {'split_settlement'},
  DateTime? now,
  String? observedScriptHash,
  List<Map<String, Object?>>? observedOutputs,
}) async {
  if (intent['version'] != 'kpr-1') {
    return const Kpr1VerificationResult.invalid(
      'unsupported_version',
      'Only KPR-1 payment intents are supported.',
    );
  }

  if (expectedHash != null &&
      computeIntentHash(intent) != expectedHash.trim().toLowerCase()) {
    return const Kpr1VerificationResult.invalid(
      'hash_mismatch',
      'Computed intent hash does not match expected hash.',
    );
  }

  final sigValid = await verifyIntentSignature(
    intent,
    publicKeyPemOrBase64: publicKeyPemOrBase64,
    expectedKeyId: expectedKeyId,
  );
  if (!sigValid) {
    return const Kpr1VerificationResult.invalid(
      'invalid_signature',
      'Intent Ed25519 signature verification failed.',
    );
  }

  final expiresRaw = intent['expiresAt'];
  if (expiresRaw is! String || expiresRaw.isEmpty) {
    return const Kpr1VerificationResult.invalid(
      'missing_expiry',
      'Intent is missing expiresAt.',
    );
  }
  final expiresAt = DateTime.tryParse(expiresRaw);
  if (expiresAt == null) {
    return const Kpr1VerificationResult.invalid(
      'invalid_expiry',
      'Intent expiresAt is not a valid ISO-8601 timestamp.',
    );
  }
  final currentTime = (now ?? DateTime.now().toUtc()).toUtc();
  if (!expiresAt.toUtc().isAfter(currentTime)) {
    return const Kpr1VerificationResult.invalid(
      'intent_expired',
      'Intent has expired.',
    );
  }

  if (intent['network'] != expectedNetwork || intent['asset'] != expectedAsset) {
    return const Kpr1VerificationResult.invalid(
      'network_or_asset_mismatch',
      'Intent network or asset does not match the active wallet context.',
    );
  }

  final template = intent['template'];
  if (template is! Map) {
    return const Kpr1VerificationResult.invalid(
      'missing_template',
      'Intent is missing template metadata.',
    );
  }
  final templateId = template['id']?.toString() ?? '';
  final scriptHash = template['scriptHash']?.toString() ?? '';
  final isPendingFinalize = template['kind'] == 'refund_window_covenant' &&
      template['status'] == 'pending_finalize';
  final isDirect = template['kind'] == 'direct_split' &&
      template['status'] == 'ready';
  if (!approvedTemplateIds.contains(templateId)) {
    return Kpr1VerificationResult.invalid(
      'unsupported_template',
      'Template "$templateId" is not approved.',
    );
  }
  if (!isPendingFinalize &&
      !isDirect &&
      !RegExp(r'^[0-9a-fA-F]{64}$').hasMatch(scriptHash)) {
    return const Kpr1VerificationResult.invalid(
      'script_hash_mismatch',
      'Intent template scriptHash is missing or malformed.',
    );
  }
  if ((isPendingFinalize || isDirect) &&
      scriptHash.isNotEmpty &&
      !RegExp(r'^[0-9a-fA-F]{64}$').hasMatch(scriptHash)) {
    return const Kpr1VerificationResult.invalid(
      'script_hash_mismatch',
      'Intent template scriptHash is malformed.',
    );
  }
  if (isDirect) {
    final settlement = intent['settlement'];
    if (settlement is! Map || settlement['mode'] != 'direct') {
      return const Kpr1VerificationResult.invalid(
        'invalid_settlement_mode',
        'Direct split intent must declare settlement.mode == "direct".',
      );
    }
  }

  final rawOutputs = intent['outputs'];
  if (rawOutputs is! List || rawOutputs.isEmpty) {
    return const Kpr1VerificationResult.invalid(
      'missing_outputs',
      'Intent does not specify any required outputs.',
    );
  }
  final rawTotal = intent['amountSompi'];
  final expectedTotal = rawTotal is String
      ? BigInt.tryParse(rawTotal)
      : (rawTotal is int ? BigInt.from(rawTotal) : null);
  if (expectedTotal == null || expectedTotal < BigInt.zero) {
    return const Kpr1VerificationResult.invalid(
      'amount_mismatch',
      'Intent amountSompi is missing or invalid.',
    );
  }

  final intentOutputs = <Map<String, Object?>>[];
  var outputsSum = BigInt.zero;
  for (final item in rawOutputs) {
    if (item is! Map) {
      return const Kpr1VerificationResult.invalid(
        'invalid_output',
        'Intent contains a malformed output entry.',
      );
    }
    final output = Map<String, Object?>.from(item);
    final rawAmount = output['amountSompi'];
    final outputAmount = rawAmount is String
        ? BigInt.tryParse(rawAmount)
        : (rawAmount is int ? BigInt.from(rawAmount) : null);
    if (outputAmount == null || outputAmount < BigInt.zero) {
      return const Kpr1VerificationResult.invalid(
        'amount_mismatch',
        'Intent output amountSompi is missing or invalid.',
      );
    }
    outputsSum += outputAmount;
    intentOutputs.add(output);
  }

  if (outputsSum != expectedTotal) {
    return const Kpr1VerificationResult.invalid(
      'amount_mismatch',
      'Sum of intent output amounts does not equal intent amountSompi.',
    );
  }

  if (observedScriptHash != null || observedOutputs != null) {
    if (isPendingFinalize && scriptHash.isEmpty) {
      return const Kpr1VerificationResult.invalid(
        'pending_finalize_requires_receipt',
        'A pending_finalize intent has no scriptHash yet; verify the /finalization receipt first.',
      );
    }
    if (isDirect && scriptHash.isEmpty) {
      if (observedScriptHash != null) {
        return const Kpr1VerificationResult.invalid(
          'script_hash_mismatch',
          'Direct split intents do not use a covenant scriptHash.',
        );
      }
      if (observedOutputs == null) {
        return const Kpr1VerificationResult.invalid(
          'missing_full_output_data',
          'observedOutputs is required.',
        );
      }
      return verifyKpr1Outputs(
        expectedScriptHash: '0' * 64,
        observedScriptHash: '0' * 64,
        intentOutputs: intentOutputs,
        observedOutputs: observedOutputs,
      );
    }
    if (observedScriptHash == null) {
      return const Kpr1VerificationResult.invalid(
        'script_hash_mismatch',
        'observedScriptHash is required when observedOutputs is provided.',
      );
    }
    if (observedOutputs == null) {
      return const Kpr1VerificationResult.invalid(
        'missing_full_output_data',
        'observedOutputs is required when observedScriptHash is provided.',
      );
    }
    return verifyKpr1Outputs(
      expectedScriptHash: scriptHash,
      observedScriptHash: observedScriptHash,
      intentOutputs: intentOutputs,
      observedOutputs: observedOutputs,
    );
  }

  return const Kpr1VerificationResult.valid();
}

/// Returns `true` when [intent] uses a live `direct_split` KPR-1 template
/// that pays merchant, tax/splits, and platform fee directly in one transaction.
bool isDirectIntent(Map<String, Object?> intent) {
  final template = intent['template'];
  final settlement = intent['settlement'];
  return template is Map &&
      template['kind'] == 'direct_split' &&
      template['status'] == 'ready' &&
      settlement is Map &&
      settlement['mode'] == 'direct';
}

/// Returns `true` when [intent] uses a live `pending_finalize` refund-window
/// covenant template whose script hash is issued by `/finalization`.
bool isPendingFinalizeIntent(Map<String, Object?> intent) {
  final template = intent['template'];
  return template is Map &&
      template['kind'] == 'refund_window_covenant' &&
      template['status'] == 'pending_finalize';
}

/// Verifies the signed receipt returned by `POST /api/checkout/invoices/{invoice}/finalization`.
///
/// Confirms Ed25519 signature integrity, escrow address, covenant state, that
/// `refundAddress` belongs to this wallet, amount/expiry binding (when passed),
/// and required `protocol` metadata (`escrow_v2` or `escrow_v3`).
Future<Kpr1VerificationResult> verifyFinalizationReceipt(
  Map<String, Object?> receipt, {
  required String publicKeyPemOrBase64,
  String? expectedKeyId,
  required String expectedRefundAddress,
  String? expectedAmountSompi,
  int? expectedExpiryTs,
  Set<String> approvedProtocolVersions = const {'escrow_v2', 'escrow_v3'},
  Set<String> allowedStates = const {'awaiting_funding'},
}) async {
  final sigValid = await verifyIntentSignature(
    receipt,
    publicKeyPemOrBase64: publicKeyPemOrBase64,
    expectedKeyId: expectedKeyId,
  );
  if (!sigValid) {
    return const Kpr1VerificationResult.invalid(
      'invalid_signature',
      'Finalization receipt Ed25519 signature verification failed.',
    );
  }

  final covenantAddress = receipt['covenantAddress'];
  if (covenantAddress is! String || covenantAddress.trim().isEmpty) {
    return const Kpr1VerificationResult.invalid(
      'missing_covenant_address',
      'Finalization receipt is missing covenantAddress.',
    );
  }

  final covenantState = receipt['covenantState'];
  if (covenantState is! String || !allowedStates.contains(covenantState)) {
    return const Kpr1VerificationResult.invalid(
      'invalid_covenant_state',
      'Finalization receipt covenantState is not payable.',
    );
  }

  final refundAddress = receipt['refundAddress'];
  if (refundAddress is! String || refundAddress.trim() != expectedRefundAddress.trim()) {
    return const Kpr1VerificationResult.invalid(
      'refund_address_mismatch',
      'Finalization receipt refundAddress does not match this wallet.',
    );
  }

  final rawAmount = receipt['amountSompi'];
  final amount = rawAmount is String
      ? BigInt.tryParse(rawAmount)
      : (rawAmount is int ? BigInt.from(rawAmount) : null);
  if (amount == null || amount < BigInt.zero) {
    return const Kpr1VerificationResult.invalid(
      'amount_mismatch',
      'Finalization receipt amountSompi is missing or invalid.',
    );
  }
  if (expectedAmountSompi != null) {
    final expected = BigInt.tryParse(expectedAmountSompi.trim());
    if (expected == null || amount != expected) {
      return const Kpr1VerificationResult.invalid(
        'amount_mismatch',
        'Finalization receipt amountSompi does not match expected amount.',
      );
    }
  }

  final expiryTs = receipt['expiryTs'];
  if (expiryTs is! int || expiryTs <= 0) {
    return const Kpr1VerificationResult.invalid(
      'expiry_mismatch',
      'Finalization receipt expiryTs is missing or invalid.',
    );
  }
  if (expectedExpiryTs != null && expiryTs != expectedExpiryTs) {
    return const Kpr1VerificationResult.invalid(
      'expiry_mismatch',
      'Finalization receipt expiryTs does not match expected expiry.',
    );
  }

  final protocol = receipt['protocol'];
  if (protocol is! Map) {
    return const Kpr1VerificationResult.invalid(
      'missing_protocol',
      'Finalization receipt is missing protocol metadata.',
    );
  }
  final version = protocol['version']?.toString() ?? '';
  if (!approvedProtocolVersions.contains(version)) {
    return Kpr1VerificationResult.invalid(
      'unsupported_protocol_version',
      'Protocol version "$version" is not approved.',
    );
  }
  final redeemScript = protocol['redeemScript'];
  if (redeemScript is! String || redeemScript.trim().isEmpty) {
    return const Kpr1VerificationResult.invalid(
      'missing_redeem_script',
      'Finalization receipt protocol is missing redeemScript.',
    );
  }
  if (version == 'escrow_v3') {
    final disputeAddr = protocol['disputeCovenantAddress'];
    final disputeScriptHash = protocol['disputeScriptHash'];
    final disputeRedeemScript = protocol['disputeRedeemScript'];
    if (disputeAddr is! String ||
        disputeAddr.trim().isEmpty ||
        disputeScriptHash is! String ||
        !RegExp(r'^[0-9a-fA-F]{64}$').hasMatch(disputeScriptHash) ||
        disputeRedeemScript is! String ||
        disputeRedeemScript.trim().isEmpty) {
      return const Kpr1VerificationResult.invalid(
        'invalid_protocol_metadata',
        'escrow_v3 receipt is missing required dispute covenant metadata.',
      );
    }
  }

  return const Kpr1VerificationResult.valid();
}
