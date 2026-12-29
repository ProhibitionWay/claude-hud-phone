/// What Claude writes, with its headings, lists, code and tables.
library;

import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:markdown/markdown.dart' as md;
import 'package:material_ui/material_ui.dart';
import 'package:url_launcher/url_launcher.dart';

import 'look.dart';
import 'parts.dart';

class Markdown extends StatefulWidget {
  const Markdown(this.text, {super.key});
  final String text;

  @override
  State<Markdown> createState() => _MarkdownState();
}

class _MarkdownState extends State<Markdown> {
  late List<md.Node> _all = _parse();
  final _taps = <TapGestureRecognizer>[];

  List<md.Node> _parse() =>
      md.Document(extensionSet: md.ExtensionSet.gitHubFlavored, encodeHtml: false).parse(widget.text);

  @override
  void didUpdateWidget(Markdown old) {
    super.didUpdateWidget(old);
    if (old.text != widget.text) _all = _parse();
  }

  void _drop() {
    for (final t in _taps) {
      t.dispose();
    }
    _taps.clear();
  }

  @override
  void dispose() {
    _drop();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    _drop();
    return _column(_blocks(_all, context.skin), 8);
  }

  Widget _column(List<Widget> all, double gap) => Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    children: [
      for (final (n, w) in all.indexed) Padding(padding: EdgeInsets.only(top: n == 0 ? 0 : gap), child: w),
    ],
  );

  static const _inline = {'strong', 'em', 'del', 'code', 'a', 'br', 'img', 'input', 'sup'};

  /// Loose text between blocks becomes a paragraph of its own, as in a short list item.
  List<Widget> _blocks(List<md.Node> nodes, Skin s) {
    final all = <Widget>[];
    var loose = <md.Node>[];
    void end() {
      if (loose.isEmpty) return;
      all.add(Text.rich(TextSpan(children: _spans(loose, s, s.body)), style: s.body));
      loose = [];
    }

    for (final n in nodes) {
      if (n is md.Element && !_inline.contains(n.tag)) {
        end();
        all.add(_block(n, s));
      } else if (n.textContent.trim().isNotEmpty || n is md.Element || loose.isNotEmpty) {
        loose.add(n);
      }
    }
    end();
    return all;
  }

  Widget _block(md.Element e, Skin s) {
    final inside = e.children ?? const <md.Node>[];
    switch (e.tag) {
      case 'h1' || 'h2' || 'h3' || 'h4' || 'h5' || 'h6':
        final level = int.parse(e.tag[1]);
        // A terminal has one size of letters.
        final size = s.terminal ? s.size : s.size + (level < 3 ? 6 - 2 * level : 1);
        final style = s.body.copyWith(fontSize: size, fontWeight: FontWeight.w700, color: s.strong);
        return Text.rich(TextSpan(children: _spans(inside, s, style)), style: style);
      case 'pre':
        return Code(e.textContent.trimRight());
      case 'blockquote':
        return Container(
          padding: const EdgeInsets.only(left: 10),
          decoration: BoxDecoration(border: Border(left: BorderSide(color: s.line, width: 3))),
          child: _column(_blocks(inside, s), 6),
        );
      case 'hr':
        return Divider(color: s.line, height: 8);
      case 'ul' || 'ol':
        final from = int.tryParse(e.attributes['start'] ?? '') ?? 1;
        final items = inside.whereType<md.Element>().toList();
        return _column([
          for (final (n, item) in items.indexed)
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                SizedBox(
                  width: e.tag == 'ol' ? 26 : 18,
                  child: Text(e.tag == 'ol' ? '${from + n}.' : (s.terminal ? '-' : '•'), style: s.body.copyWith(color: s.dim)),
                ),
                Expanded(child: _column(_blocks(item.children ?? const [], s), 4)),
              ],
            ),
        ], 4);
      case 'table':
        final rows = <TableRow>[];
        for (final part in inside.whereType<md.Element>()) {
          for (final row in (part.children ?? const <md.Node>[]).whereType<md.Element>()) {
            final style = s.body.copyWith(
              fontSize: s.size - 1,
              fontWeight: part.tag == 'thead' ? FontWeight.w700 : null,
            );
            rows.add(TableRow(children: [
              for (final cell in (row.children ?? const <md.Node>[]).whereType<md.Element>())
                ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 260),
                  child: Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 5),
                    child: Text.rich(TextSpan(children: _spans(cell.children ?? const [], s, style)), style: style),
                  ),
                ),
            ]));
          }
        }
        final wide = rows.fold(0, (n, r) => r.children.length > n ? r.children.length : n);
        for (final r in rows) {
          while (r.children.length < wide) {
            r.children.add(const SizedBox());
          }
        }
        return SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Table(
            defaultColumnWidth: const IntrinsicColumnWidth(),
            border: TableBorder.all(color: s.line),
            children: rows,
          ),
        );
      default:
        return _column(_blocks(inside, s), 6);
    }
  }

  List<InlineSpan> _spans(List<md.Node> nodes, Skin s, TextStyle style) {
    final all = <InlineSpan>[];
    for (final n in nodes) {
      if (n is! md.Element) {
        all.add(TextSpan(text: n.textContent, style: style));
        continue;
      }
      final inside = n.children ?? const <md.Node>[];
      switch (n.tag) {
        case 'strong':
          all.addAll(_spans(inside, s, style.copyWith(fontWeight: FontWeight.w700, color: s.strong)));
        case 'em':
          all.addAll(_spans(inside, s, style.copyWith(fontStyle: FontStyle.italic)));
        case 'del':
          all.addAll(_spans(inside, s, style.copyWith(decoration: TextDecoration.lineThrough)));
        case 'code':
          final code = style.copyWith(
            fontFamily: 'monospace',
            fontSize: (style.fontSize ?? s.size) * 0.9,
            color: s.accent,
            backgroundColor: s.terminal ? null : s.card,
          );
          all.add(TextSpan(text: n.textContent, style: code));
        case 'a':
          final to = Uri.tryParse(n.attributes['href'] ?? '');
          // Paths on the PC lead nowhere from here.
          final web = to != null && (to.isScheme('https') || to.isScheme('http'));
          TapGestureRecognizer? tap;
          if (web) {
            tap = TapGestureRecognizer()..onTap = () => _open(to);
            _taps.add(tap);
          }
          final link = style.copyWith(color: s.accent, decoration: web ? TextDecoration.underline : null);
          all.add(TextSpan(text: n.textContent, style: link, recognizer: tap));
        case 'br':
          all.add(const TextSpan(text: '\n'));
        case 'img':
          all.add(TextSpan(text: n.attributes['alt'] ?? '', style: style.copyWith(color: s.dim)));
        case 'input':
          all.add(TextSpan(text: n.attributes.containsKey('checked') ? '☑ ' : '☐ ', style: style));
        default:
          all.addAll(_spans(inside, s, style));
      }
    }
    return all;
  }

  /// The whole address is shown first: its text may say something else.
  Future<void> _open(Uri to) async {
    if (await sure(context, 'Open this page?', [('$to', null)], 'Open')) {
      await launchUrl(to, mode: LaunchMode.externalApplication);
    }
  }
}

/// Code or a command, with a button that copies it.
class Code extends StatelessWidget {
  const Code(this.text, {super.key, this.color, this.high = 320});
  final String text;
  final Color? color;
  final double high;

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    return Stack(
      children: [
        Container(
          width: double.infinity,
          constraints: BoxConstraints(maxHeight: high),
          decoration: s.boxed(s.deep, s.line),
          child: SingleChildScrollView(
            padding: const EdgeInsets.fromLTRB(8, 8, 34, 8),
            child: SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: Text(text, style: s.mono.copyWith(color: color)),
            ),
          ),
        ),
        Positioned(
          right: 0,
          top: 0,
          child: IconButton(
            tooltip: 'Copy',
            visualDensity: VisualDensity.compact,
            iconSize: 16,
            color: s.dim,
            icon: const Icon(Icons.copy),
            onPressed: () {
              Clipboard.setData(ClipboardData(text: text));
              tell(context, 'Copied');
            },
          ),
        ),
      ],
    );
  }
}
