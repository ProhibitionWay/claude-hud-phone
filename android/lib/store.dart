import 'package:flutter_secure_storage/flutter_secure_storage.dart';

/// What stays on the phone: the key of this phone and a few choices. Encrypted with a key of the Android Keystore.
abstract class Store {
  Future<String?> read(String key);
  Future<void> write(String key, String? value);
}

class SecureStore implements Store {
  static const _it = FlutterSecureStorage();

  @override
  Future<String?> read(String key) => _it.read(key: key);

  @override
  Future<void> write(String key, String? value) =>
      value == null ? _it.delete(key: key) : _it.write(key: key, value: value);
}

class MemoryStore implements Store {
  final all = <String, String>{};

  @override
  Future<String?> read(String key) async => all[key];

  @override
  Future<void> write(String key, String? value) async =>
      value == null ? all.remove(key) : all[key] = value;
}
