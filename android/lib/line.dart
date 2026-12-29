/// The encrypted line to the PC and its looks, from the library in `crates/claude-phone`.
library;

import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:typed_data';

import 'package:ffi/ffi.dart';

typedef _Text = Pointer<Utf8>;

/// The library. On a PC only for tests.
class Native {
  Native._(DynamicLibrary lib)
    : _start = lib.lookupFunction<Pointer Function(_Text, Pointer<NativeFunction<Void Function()>>),
          Pointer Function(_Text, Pointer<NativeFunction<Void Function()>>)>('phone_start'),
      _news = lib.lookupFunction<_Text Function(Pointer), _Text Function(Pointer)>('phone_news'),
      _say = lib.lookupFunction<Bool Function(Pointer, _Text), bool Function(Pointer, _Text)>('phone_say'),
      _free = lib.lookupFunction<Void Function(_Text), void Function(_Text)>('phone_free'),
      _end = lib.lookupFunction<Void Function(Pointer), void Function(Pointer)>('phone_end'),
      _colors = lib.lookupFunction<_Text Function(_Text), _Text Function(_Text)>('phone_colors'),
      life = lib.lookupFunction<Pointer<Void> Function(), Pointer<Void> Function()>('phone_life'),
      endLife = lib.lookupFunction<Void Function(Pointer<Void>), void Function(Pointer<Void>)>('phone_life_end'),
      _figure = lib.lookupFunction<Pointer<Uint32> Function(Pointer<Void>, _Text, _Text, Float, Float, Float),
          Pointer<Uint32> Function(Pointer<Void>, _Text, _Text, double, double, double)>('phone_figure'),
      _drop = lib.lookupFunction<Void Function(Pointer<Uint32>), void Function(Pointer<Uint32>)>('phone_drop');

  static final Native it = Native._(DynamicLibrary.open(Platform.isAndroid
      ? 'libclaude_phone.so'
      : Platform.environment['CLAUDE_PHONE'] ?? '${Directory.current.parent.path}/target/debug/claude_phone.dll'));

  final Pointer Function(_Text, Pointer<NativeFunction<Void Function()>>) _start;
  final _Text Function(Pointer) _news;
  final bool Function(Pointer, _Text) _say;
  final void Function(_Text) _free;
  final void Function(Pointer) _end;
  final _Text Function(_Text) _colors;

  /// What Jarvis in 3D keeps from picture to picture, until `endLife`.
  final Pointer<Void> Function() life;
  final void Function(Pointer<Void>) endLife;
  final Pointer<Uint32> Function(Pointer<Void>, _Text, _Text, double, double, double) _figure;
  final void Function(Pointer<Uint32>) _drop;

  String? _read(_Text text) {
    if (text == nullptr) return null;
    final read = text.toDartString();
    _free(text);
    return read;
  }

  Map<String, int> colors(String look) => using((a) {
    final all = jsonDecode(_read(_colors(look.toNativeUtf8(allocator: a)))!) as Map<String, dynamic>;
    return all.cast<String, int>();
  });

  /// See `written` in `crates/claude-phone/src/picture.rs`.
  Uint32List figure(Pointer<Void> life, String look, String mood, double t, double size, double pixels) => using((a) {
    final all = _figure(life, look.toNativeUtf8(allocator: a), mood.toNativeUtf8(allocator: a), t, size, pixels);
    final copy = Uint32List.fromList(all.asTypedList(all.value));
    _drop(all);
    return copy;
  });
}

/// What the app needs of a line; tests have their own.
abstract class Talks {
  bool say(Map<String, dynamic> what);
  void end();
}

class Line implements Talks {
  Line._(this._call, this._hear);

  /// One for as long as the app runs: other threads may call it after the end of a line.
  static final _wake = NativeCallable<Void Function()>.listener(_drain);
  static final _open = <Line>{};

  Pointer _call;
  final void Function(Map<String, dynamic>) _hear;

  /// `{"code": ..}` from the screen of the PC, or `{"peer": ..}`. Null: it is neither.
  static Line? start(Map<String, dynamic> what, void Function(Map<String, dynamic>) hear) => using((a) {
    final call = Native.it._start(jsonEncode(what).toNativeUtf8(allocator: a), _wake.nativeFunction);
    if (call == nullptr) return null;
    final line = Line._(call, hear);
    _open.add(line);
    // It may have had news before it was in the list.
    Future.microtask(line._read);
    return line;
  });

  static void _drain() {
    for (final line in _open.toList()) {
      line._read();
    }
  }

  void _read() {
    while (_call != nullptr) {
      final news = Native.it._read(Native.it._news(_call));
      if (news == null) return;
      _hear(jsonDecode(news) as Map<String, dynamic>);
    }
  }

  @override
  bool say(Map<String, dynamic> what) =>
      _call != nullptr && using((a) => Native.it._say(_call, jsonEncode(what).toNativeUtf8(allocator: a)));

  @override
  void end() {
    if (_call == nullptr) return;
    _open.remove(this);
    Native.it._end(_call);
    _call = nullptr;
  }
}
