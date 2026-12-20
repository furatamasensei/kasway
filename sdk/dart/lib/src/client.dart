import 'dart:convert';

import 'package:http/http.dart' as http;

import 'generated.dart';

const String defaultBaseUrl = 'https://api-sandbox.kasway.xyz/api';

class KaswayException implements Exception {
  const KaswayException({
    required this.statusCode,
    required this.message,
    required this.rawBody,
    this.code,
  });

  final int statusCode;
  final String message;
  final String rawBody;
  final String? code;

  @override
  String toString() => code != null
      ? 'KaswayException($statusCode $code): $message'
      : 'KaswayException($statusCode): $message';
}

class KaswayClient {
  KaswayClient({
    String baseUrl = defaultBaseUrl,
    this.bearerToken,
    this.internalToken,
    http.Client? httpClient,
    Map<String, String>? defaultHeaders,
  })  : baseUrl = baseUrl.replaceAll(RegExp(r'/+$'), ''),
        _httpClient = httpClient ?? http.Client(),
        _defaultHeaders = Map.unmodifiable(defaultHeaders ?? const {}) {
    apiKeys = ApiKeysApi(this);
    account = AccountApi(this);
    admin = AdminApi(this);
    arbitration = ArbitrationApi(this);
    auth = AuthApi(this);
    checkout = CheckoutApi(this);
    explorer = ExplorerApi(this);
    internal = InternalApi(this);
    invoices = InvoicesApi(this);
    paymentLinks = PaymentLinksApi(this);
    public = PublicApi(this);
    stores = StoresApi(this);
    subscriptions = SubscriptionsApi(this);
    webhooks = WebhooksApi(this);
  }

  final String baseUrl;
  final String? bearerToken;
  final String? internalToken;
  final http.Client _httpClient;
  final Map<String, String> _defaultHeaders;

  late final ApiKeysApi apiKeys;
  late final AccountApi account;
  late final AdminApi admin;
  late final ArbitrationApi arbitration;
  late final AuthApi auth;
  late final CheckoutApi checkout;
  late final ExplorerApi explorer;
  late final InternalApi internal;
  late final InvoicesApi invoices;
  late final PaymentLinksApi paymentLinks;
  late final PublicApi public;
  late final StoresApi stores;
  late final SubscriptionsApi subscriptions;
  late final WebhooksApi webhooks;

  Uri buildUri(String path, [Map<String, dynamic>? query]) {
    final normalizedPath = path.startsWith('/') ? path : '/$path';
    final uri = Uri.parse('$baseUrl$normalizedPath');
    if (query == null || query.isEmpty) return uri;

    final filtered = <String, String>{};
    for (final entry in query.entries) {
      final value = entry.value;
      if (value == null) continue;
      final str = value.toString();
      if (str.isEmpty) continue;
      filtered[entry.key] = str;
    }
    return filtered.isEmpty ? uri : uri.replace(queryParameters: filtered);
  }

  Future<dynamic> request(
    String method,
    String path, {
    Map<String, dynamic>? query,
    Object? body,
    Map<String, String>? headers,
  }) async {
    final uri = buildUri(path, query);
    final reqHeaders = <String, String>{
      'Accept': 'application/json',
      ..._defaultHeaders,
      if (bearerToken != null && bearerToken!.isNotEmpty)
        'Authorization': 'Bearer $bearerToken',
      if (internalToken != null && internalToken!.isNotEmpty)
        'x-internal-api-token': internalToken!,
      ...?headers,
    };

    String? encodedBody;
    if (body != null) {
      reqHeaders['Content-Type'] = 'application/json';
      encodedBody = jsonEncode(body);
    }

    final req = http.Request(method, uri);
    req.headers.addAll(reqHeaders);
    if (encodedBody != null) {
      req.body = encodedBody;
    }

    final streamed = await _httpClient.send(req);
    final rawBody = await streamed.stream.bytesToString();

    if (streamed.statusCode < 200 || streamed.statusCode >= 300) {
      var message = 'Kasway API error (${streamed.statusCode})';
      String? code;
      try {
        final decoded = jsonDecode(rawBody);
        if (decoded is Map<String, dynamic>) {
          final m = decoded['message'];
          final c = decoded['code'];
          if (m is String && m.isNotEmpty) message = m;
          if (c is String && c.isNotEmpty) code = c;
        }
      } catch (_) {
        final trimmed = rawBody.trim();
        if (trimmed.isNotEmpty) {
          message = trimmed.length > 200 ? trimmed.substring(0, 200) : trimmed;
        }
      }
      throw KaswayException(
        statusCode: streamed.statusCode,
        message: message,
        rawBody: rawBody,
        code: code,
      );
    }

    if (streamed.statusCode == 204 || rawBody.trim().isEmpty) {
      return null;
    }
    return jsonDecode(rawBody);
  }

  void close() => _httpClient.close();
}
