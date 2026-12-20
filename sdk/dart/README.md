# kasway_sdk (Dart / Flutter SDK)

Official Dart/Flutter SDK for the Kasway API (`resources/openapi.json`).

## Quickstart

```dart
import 'package:kasway_sdk/kasway_sdk.dart';

Future<void> main() async {
  final client = KaswayClient(
    baseUrl: 'https://api-sandbox.kasway.xyz/api',
    bearerToken: 'kwt_...',
  );
  final networks = await client.public.getNetworks();
  print(networks);
  client.close();
}
```

## Regenerate & Test

```bash
node ../../sdk/scripts/generate.mjs
dart pub get
dart analyze
dart test
```
