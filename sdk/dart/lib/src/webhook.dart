import 'dart:convert';

import 'package:crypto/crypto.dart';

const String _signaturePrefix = 'sha256=';
final RegExp _hex64 = RegExp(r'^[0-9a-f]{64}$');
final RegExp _digitsOnly = RegExp(r'^\d+$');

String computeWebhookSignature({
  required String secret,
  required String timestamp,
  required String body,
}) {
  final hmac = Hmac(sha256, utf8.encode(secret));
  final digest = hmac.convert(utf8.encode('$timestamp.$body'));
  return '$_signaturePrefix${digest.toString()}';
}

bool verifyWebhookSignature({
  required String secret,
  required String timestamp,
  required String body,
  required String signature,
  int maxAgeSeconds = 0,
  int? nowSeconds,
}) {
  if (secret.isEmpty || timestamp.isEmpty || signature.isEmpty) return false;
  if (!signature.startsWith(_signaturePrefix)) return false;

  final providedHex = signature.substring(_signaturePrefix.length);
  if (!_hex64.hasMatch(providedHex)) return false;

  if (maxAgeSeconds > 0) {
    if (!_digitsOnly.hasMatch(timestamp)) return false;
    final parsed = int.tryParse(timestamp);
    if (parsed == null) return false;
    final now = nowSeconds ?? (DateTime.now().millisecondsSinceEpoch ~/ 1000);
    if ((now - parsed).abs() > maxAgeSeconds) return false;
  }

  final expectedHex = computeWebhookSignature(
    secret: secret,
    timestamp: timestamp,
    body: body,
  ).substring(_signaturePrefix.length);

  return _constantTimeEquals(providedHex, expectedHex);
}

bool _constantTimeEquals(String a, String b) {
  if (a.length != b.length) return false;
  var diff = 0;
  for (var i = 0; i < a.length; i++) {
    diff |= a.codeUnitAt(i) ^ b.codeUnitAt(i);
  }
  return diff == 0;
}
