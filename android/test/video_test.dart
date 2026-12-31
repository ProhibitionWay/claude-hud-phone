import 'dart:convert';
import 'dart:io';

import 'package:claude_hud_phone/items.dart';
import 'package:claude_hud_phone/video.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake.dart';

/// One transparent dot, as a PNG.
const _dot = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==';

void main() {
  testWidgets('a video is in the gallery, comes in pieces and goes to the player', (t) async {
    final pc = await open(t);
    String? played;
    List<int>? bytes;
    t.binding.defaultBinaryMessenger.setMockMethodCallHandler(const MethodChannel('claude_hud/video'), (call) async {
      played = call.arguments as String;
      bytes = File(played!).readAsBytesSync();
      return null;
    });
    fake.answers = (what) => switch (what['do']) {
      'assets' => [
        {'item': 3, 'what': 'file', 'nth': 0, 'name': 'made.mp4', 'sound': false, 'video': true},
      ],
      'more' when what['small'] == true => {'data': _dot},
      // Two pieces.
      'more' when what['from'] == 0 => {'size': 5, 'data': base64Encode([1, 2, 3])},
      'more' when what['from'] == 3 => {'size': 5, 'data': base64Encode([4, 5])},
      _ => null,
    };
    Navigator.of(t.element(find.byType(Scaffold).first)).push(MaterialPageRoute<void>(builder: (_) => Gallery(pc)));
    await settle(t);
    expect(find.byType(VideoTile), findsOneWidget);
    await t.tap(find.byType(VideoTile));
    await settle(t);
    expect(played, endsWith('video.mp4'));
    expect(bytes, [1, 2, 3, 4, 5]);
    // The wait is gone.
    expect(find.byType(AlertDialog), findsNothing);
    await end(t, pc);
  });
}
