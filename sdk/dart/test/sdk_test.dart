import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:kasway_sdk/kasway_sdk.dart';
import 'package:test/test.dart';

void main() {
  test('normalizes URL, omits empty query params, encodes path segments, and sends auth headers', () async {
    final seen = <http.Request>[];
    final client = KaswayClient(
      baseUrl: 'https://api-sandbox.kasway.xyz/api///',
      bearerToken: 'kwt_test',
      internalToken: 'internal_secret',
      httpClient: MockClient((request) async {
        seen.add(request);
        return http.Response(jsonEncode({'ok': true}), 200);
      }),
    );

    final res = await client.public.getNetworksByNetwork('tn 10/a?b#c');
    expect(res, {'ok': true});
    expect(
      seen[0].url.toString(),
      'https://api-sandbox.kasway.xyz/api/networks/tn%2010%2Fa%3Fb%23c',
    );
    expect(seen[0].headers['Authorization'], 'Bearer kwt_test');
    expect(seen[0].headers['x-internal-api-token'], 'internal_secret');

    await client.request(
      'GET',
      'stores',
      query: {'page': 2, 'empty': '', 'missing': null},
    );
    expect(seen[1].url.toString(), 'https://api-sandbox.kasway.xyz/api/stores?page=2');
  });

  test('decodes JSON error and falls back cleanly on non-JSON body', () async {
    final jsonClient = KaswayClient(
      httpClient: MockClient(
        (_) async => http.Response(
          jsonEncode({'message': 'Invoice expired', 'code': 'invoice_expired'}),
          422,
          headers: {'content-type': 'application/json'},
        ),
      ),
    );
    await expectLater(
      () => jsonClient.public.getNetworks(),
      throwsA(
        isA<KaswayException>()
            .having((e) => e.statusCode, 'statusCode', 422)
            .having((e) => e.message, 'message', 'Invoice expired')
            .having((e) => e.code, 'code', 'invoice_expired'),
      ),
    );

    final htmlClient = KaswayClient(
      httpClient: MockClient(
        (_) async => http.Response('<html>502 Bad Gateway</html>', 502),
      ),
    );
    await expectLater(
      () => htmlClient.public.getNetworks(),
      throwsA(
        isA<KaswayException>()
            .having((e) => e.statusCode, 'statusCode', 502)
            .having((e) => e.rawBody, 'rawBody', contains('502 Bad Gateway')),
      ),
    );
  });

  test('verifies webhook signatures fail-closed', () {
    const secret = 'whsec_test_123';
    const ts = '1700000000';
    const body = '{"event":"invoice.paid","id":"inv_1"}';
    final sig = computeWebhookSignature(secret: secret, timestamp: ts, body: body);

    expect(
      verifyWebhookSignature(
        secret: secret,
        timestamp: ts,
        body: body,
        signature: sig,
        maxAgeSeconds: 300,
        nowSeconds: 1700000120,
      ),
      isTrue,
    );
    expect(
      verifyWebhookSignature(secret: secret, timestamp: ts, body: '$body ', signature: sig),
      isFalse,
    );
    expect(
      verifyWebhookSignature(secret: 'wrong', timestamp: ts, body: body, signature: sig),
      isFalse,
    );
    expect(
      verifyWebhookSignature(
        secret: secret,
        timestamp: ts,
        body: body,
        signature: sig.replaceFirst('sha256=', ''),
      ),
      isFalse,
    );
    expect(
      verifyWebhookSignature(
        secret: secret,
        timestamp: ts,
        body: body,
        signature: 'sha256=${sig.substring(7).toUpperCase()}',
      ),
      isFalse,
    );
    expect(
      verifyWebhookSignature(secret: secret, timestamp: ts, body: body, signature: 'sha256=deadbeef'),
      isFalse,
    );
    expect(
      verifyWebhookSignature(
        secret: secret,
        timestamp: 'bad',
        body: body,
        signature: computeWebhookSignature(secret: secret, timestamp: 'bad', body: body),
        maxAgeSeconds: 300,
        nowSeconds: 1700000000,
      ),
      isFalse,
    );
    expect(
      verifyWebhookSignature(
        secret: secret,
        timestamp: ts,
        body: body,
        signature: sig,
        maxAgeSeconds: 300,
        nowSeconds: 1700000500,
      ),
      isFalse,
    );
  });
}
