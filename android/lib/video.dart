/// A video Claude has sent: its small picture, and on a tap all of it, in pieces, then played by `VideoScreen.kt`.
library;

import 'dart:convert';
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'look.dart';
import 'parts.dart';
import 'pc.dart';

const _channel = MethodChannel('claude_hud/video');

/// More than this is not fetched to a phone.
const _most = 500 * 1000 * 1000;

/// Fetches the whole file, a piece at a time, and plays it. `stop`: the owner has closed the wait.
Future<void> _fetch(Pc pc, int item, int n, String name, ValueNotifier<double> done, bool Function() stop) async {
  final ending = name.contains('.') ? name.split('.').last.toLowerCase() : 'mp4';
  final folder = Directory('${Directory.systemTemp.path}/videos');
  // Only the one that is watched stays.
  if (folder.existsSync()) folder.deleteSync(recursive: true);
  folder.createSync(recursive: true);
  final file = File('${folder.path}/video.$ending');
  final to = file.openSync(mode: FileMode.write);
  try {
    var from = 0, size = 1;
    while (from < size) {
      final v = await pc.ask('more', {'what': 'file', 'item': item, 'nth': n, 'from': from}) as Json;
      if (stop()) return;
      size = v['size'] as int;
      if (size > _most) throw const Refused('This video is too big for the phone');
      final piece = base64Decode(v['data'] as String);
      if (piece.isEmpty) throw const Refused('The file changed on the PC. Tap to try again');
      to.writeFromSync(piece);
      from += piece.length;
      done.value = from / size;
    }
  } finally {
    to.closeSync();
  }
  await _channel.invokeMethod<void>('play', file.path);
}

/// Shows how much of it is there, then plays it.
Future<void> playVideo(BuildContext context, Pc pc, int item, int n, String name) async {
  final done = ValueNotifier(0.0), why = ValueNotifier<String?>(null);
  var closed = false;
  final navigator = Navigator.of(context);
  final wait = DialogRoute<void>(
    context: context,
    builder: (context) {
      final s = context.skin;
      return AlertDialog(
        backgroundColor: s.deep,
        title: Text(name, style: s.head, maxLines: 2, overflow: TextOverflow.ellipsis),
        content: ListenableBuilder(
          listenable: Listenable.merge([done, why]),
          builder: (context, _) => why.value != null
              ? Text(why.value!, style: s.body)
              : Column(mainAxisSize: MainAxisSize.min, children: [
                  LinearProgressIndicator(value: done.value, color: s.accent),
                  const SizedBox(height: 8),
                  Text('${(done.value * 100).floor()}% from the PC', style: s.small),
                ]),
        ),
        actions: [Press('Close', () => Navigator.pop(context), small: true)],
      );
    },
  );
  navigator.push(wait).then((_) => closed = true);
  try {
    await _fetch(pc, item, n, name, done, () => closed);
    if (!closed) navigator.removeRoute(wait);
  } on Refused catch (e) {
    why.value = e.why;
  } on PlatformException catch (e) {
    why.value = e.message ?? "This video can't be played here";
  } on FileSystemException {
    why.value = 'The phone has too little room';
  }
}

/// The small picture of a video, with the sign that it plays.
class VideoTile extends StatelessWidget {
  const VideoTile({super.key, required this.pc, required this.item, required this.n, required this.name, required this.picture});
  final Pc pc;
  final int item, n;
  final String name;
  final Widget Function(VoidCallback open) picture;

  @override
  Widget build(BuildContext context) {
    void open() => playVideo(context, pc, item, n, name);
    return Semantics(
      button: true,
      label: 'Play $name',
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: open,
        child: Stack(alignment: Alignment.center, children: [
          picture(open),
          const IgnorePointer(
            child: CircleAvatar(
              radius: 18,
              backgroundColor: Color(0xa0000000),
              child: Icon(Icons.play_arrow, color: Color(0xffffffff)),
            ),
          ),
        ]),
      ),
    );
  }
}
