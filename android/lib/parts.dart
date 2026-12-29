/// Small things that all pages use.
library;

import 'package:material_ui/material_ui.dart';

import 'look.dart';
import 'pc.dart';

/// A button as on the PC. `on`: it is switched on.
class Press extends StatelessWidget {
  const Press(this.text, this.go, {super.key, this.on = false, this.color, this.small = false, this.icon, this.about});
  final String text;
  final VoidCallback? go;
  final bool on, small;
  final Color? color;
  final IconData? icon;

  /// Said to screen readers, and shown on a long press.
  final String? about;

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    final color = go == null ? s.dim.withValues(alpha: 0.6) : (on ? s['chosen'] : this.color ?? s.text);
    final style = (small ? s.small : s.body).copyWith(color: color);
    final child = Material(
      // Another look begins anew: what is left of a touch has the old colours.
      key: ValueKey(s.look),
      animationDuration: Duration.zero,
      color: on ? s['marked'] : s['button'],
      shape: s.box(on ? s.accent : s['edge']),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: go,
        splashColor: s['pressed'],
        highlightColor: s['pressed'].withValues(alpha: 0.6),
        child: ConstrainedBox(
          constraints: BoxConstraints(minHeight: small ? 32 : 38, minWidth: small ? 32 : 40),
          child: Padding(
            padding: EdgeInsets.symmetric(horizontal: small ? 9 : 12, vertical: 4),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                if (icon != null) Icon(icon, size: small ? 16 : 18, color: color),
                if (icon != null && text.isNotEmpty) const SizedBox(width: 6),
                if (text.isNotEmpty) Flexible(child: Text(text, style: style, maxLines: 1, overflow: TextOverflow.ellipsis)),
              ],
            ),
          ),
        ),
      ),
    );
    final button = Semantics(container: true, button: true, toggled: on ? true : null, enabled: go != null, child: child);
    return about == null ? button : Tooltip(message: about!, child: button);
  }
}

/// A box with a thin line around it.
class Box extends StatelessWidget {
  const Box({super.key, required this.child, this.line, this.fill, this.pad = const EdgeInsets.all(8)});
  final Widget child;
  final Color? line, fill;
  final EdgeInsets pad;

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    return Container(
      width: double.infinity,
      decoration: s.boxed(fill ?? s.card, line ?? s.line),
      padding: pad,
      child: child,
    );
  }
}

/// The line under a title, that fades to the right.
class FadingLine extends StatelessWidget {
  const FadingLine({super.key});

  @override
  Widget build(BuildContext context) => Container(
    height: 1.5,
    margin: const EdgeInsets.symmetric(vertical: 6),
    decoration: BoxDecoration(
      gradient: LinearGradient(colors: [context.skin.accent, context.skin.accent.withValues(alpha: 0)]),
    ),
  );
}

class Busy extends StatelessWidget {
  const Busy({super.key, this.size = 14});
  final double size;

  @override
  Widget build(BuildContext context) => SizedBox.square(
    dimension: size,
    child: CircularProgressIndicator(strokeWidth: 2, color: context.skin.accent),
  );
}

void tell(BuildContext context, String text) {
  if (!context.mounted) return;
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(text)));
}

/// Does it, and says why if the PC refuses. Whether it was done.
Future<bool> attempt(BuildContext context, Future<dynamic> Function() what) async {
  try {
    await what();
    return true;
  } on Refused catch (e) {
    if (context.mounted) tell(context, e.why);
    return false;
  }
}

/// A question before something that costs or can't be taken back.
Future<bool> sure(BuildContext context, String title, List<(String, Color?)> lines, String yes, {Color? color}) async {
  final s = context.skin;
  final answer = await showDialog<bool>(
    context: context,
    builder: (context) => AlertDialog(
      title: Text(title, style: s.head),
      content: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            for (final (line, color) in lines)
              Padding(padding: const EdgeInsets.only(bottom: 8), child: Text(line, style: s.body.copyWith(color: color))),
          ],
        ),
      ),
      actions: [
        Press('Cancel', () => Navigator.pop(context, false)),
        Press(yes, () => Navigator.pop(context, true), color: color ?? s.accent),
      ],
    ),
  );
  return answer ?? false;
}

/// One of several, in a sheet from below: value, name, what it is about.
Future<T?> choose<T>(BuildContext context, String title, List<(T, String, String)> all, T? now) {
  final s = context.skin;
  return showModalBottomSheet<T>(
    context: context,
    isScrollControlled: true,
    builder: (context) => SafeArea(
      child: ConstrainedBox(
        constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * 0.75),
        child: ListView(
          shrinkWrap: true,
          padding: const EdgeInsets.all(14),
          children: [
            Text(title, style: s.head),
            const FadingLine(),
            for (final (value, name, about) in all)
              ListTile(
                contentPadding: const EdgeInsets.symmetric(horizontal: 4),
                dense: true,
                leading: now == null
                    ? null
                    : Icon(value == now ? Icons.radio_button_checked : Icons.radio_button_off, color: s.accent, size: 20),
                title: Text(name, style: s.body),
                subtitle: about.isEmpty ? null : Text(about, style: s.small),
                onTap: () => Navigator.pop(context, value),
              ),
          ],
        ),
      ),
    ),
  );
}

/// 3m 53s
String span(int s) => s >= 3600
    ? '${s ~/ 3600}h ${s ~/ 60 % 60}m'
    : s >= 60
    ? '${s ~/ 60}m ${s % 60}s'
    : '${s}s';

/// 0:07
String clock(int s) => '${s ~/ 60}:${(s % 60).toString().padLeft(2, '0')}';

/// How long ago, short: now, 5m, 3h, 2d.
String ago(int at) {
  final s = DateTime.now().millisecondsSinceEpoch ~/ 1000 - at;
  if (s < 60) return 'now';
  if (s < 3600) return '${s ~/ 60}m';
  if (s < 86400) return '${s ~/ 3600}h';
  return '${s ~/ 86400}d';
}
