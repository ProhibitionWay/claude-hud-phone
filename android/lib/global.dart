/// Global Chat: the chat of the PC, with its nickname and its messages (`docs/GLOBAL-CHAT.md`). The phone connects to nothing
/// of its own: it asks the PC every 2 seconds while the page is in front.
library;

import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'items.dart';
import 'look.dart';
import 'pages.dart';
import 'parts.dart';
import 'pc.dart';

const _quick = ['👍', '👎', '❤️', '😂', '😮', '😢'];
const _warning = 'Public chat: never share personal information, addresses, passwords or keys.';
const _longest = 500;

class GlobalChat extends StatefulWidget {
  const GlobalChat(this.pc, {super.key});
  final Pc pc;

  @override
  State<GlobalChat> createState() => _GlobalChatState();
}

class _GlobalChatState extends State<GlobalChat> {
  final _draft = TextEditingController(), _name = TextEditingController();
  late final Timer _every;

  /// The last answer of the PC, and the messages of the last one that had them.
  Json? _page;
  List<Json> _posts = const [];
  bool _earlier = false, _naming = false, _asking = false, _again = false;
  int _more = 0;
  String? _problem, _editing;

  /// What was in the field before a message was put there to be edited.
  String _aside = '';

  Pc get pc => widget.pc;

  @override
  void initState() {
    super.initState();
    _every = Timer.periodic(const Duration(seconds: 2), (_) => _look());
    _look();
  }

  @override
  void dispose() {
    _every.cancel();
    _draft.dispose();
    _name.dispose();
    super.dispose();
  }

  Future<void> _look() async {
    final life = WidgetsBinding.instance.lifecycleState;
    // Behind, or not connected: asking would call the PC again, and say that the page was seen.
    if (!mounted || (life != null && life != AppLifecycleState.resumed) || pc.reach.value != Reach.there) return;
    if (_asking) {
      _again = true;
      return;
    }
    _asking = true;
    try {
      final page = await pc.ask('global', {'mark': _page?['mark'] ?? '', 'more': _more}) as Json;
      if (!mounted) return;
      setState(() {
        _page = page;
        _problem = null;
        if (page['posts'] != null) {
          _posts = (page['posts'] as List).cast<Json>();
          _earlier = page['earlier'] == true;
        }
      });
    } on Refused catch (e) {
      if (mounted) setState(() => _problem = e.why);
    } finally {
      _asking = false;
      // What was asked for while the last one was under way.
      if (_again) {
        _again = false;
        unawaited(_look());
      }
    }
  }

  /// Asks the PC to do it, and then for the page as it is now.
  Future<bool> _do(String what, Json more) async {
    final done = await attempt(context, () => pc.ask(what, more));
    if (done) await _look();
    return done;
  }

  Future<void> _join() async {
    if (await _do('global_join', {'name': _name.text}) && mounted) setState(() => _naming = false);
  }

  Future<void> _send() async {
    final text = _draft.text.trim(), post = _editing;
    // Emptying an edited message would delete it: that has its own button.
    if (text.isEmpty) return;
    if (!await _do('global_say', {'text': text, 'post': ?post}) || !mounted) return;
    if (post == null) {
      _draft.clear();
    } else {
      _stop();
    }
  }

  void _stop() => setState(() {
    _editing = null;
    _draft.text = _aside;
  });

  void _edit(Json p) => setState(() {
    if (_editing == null) _aside = _draft.text;
    _editing = p['post'] as String;
    _draft.text = '${p['text']}';
  });

  Future<void> _delete(Json p) async {
    if (!await sure(context, 'Delete your message?', [('Delete can\'t unsend what was already read or copied.', null)], 'Delete',
        color: context.skin.warn)) {
      return;
    }
    if (!mounted) return;
    if (await _do('global_say', {'text': '', 'post': p['post']}) && mounted && _editing == p['post']) _stop();
  }

  Future<void> _vote(Json p) async {
    if (!await sure(context, 'Vote To Remove?',
        [('With 3 votes this message is gone for everyone. A vote can\'t be taken back.', null)], 'Vote')) {
      return;
    }
    if (mounted) await _do('global_vote', {'post': p['post']});
  }

  Future<void> _react(Json p) async {
    final other = TextEditingController();
    final emoji = await showModalBottomSheet<String>(
      context: context,
      isScrollControlled: true,
      builder: (context) => Padding(
        padding: EdgeInsets.fromLTRB(14, 14, 14, 14 + MediaQuery.viewInsetsOf(context).bottom),
        child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Wrap(spacing: 6, runSpacing: 6, children: [
            for (final e in _quick) Press(e, () => Navigator.pop(context, e)),
          ]),
          const SizedBox(height: 10),
          Entry(other, 'Or another one from the keyboard', plain: true, go: (t) => Navigator.pop(context, t.trim())),
        ]),
      ),
    );
    if (emoji != null && emoji.isNotEmpty && mounted) await _do('global_react', {'post': p['post'], 'emoji': emoji});
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin, page = _page;
    final name = page?['name'] as String?;
    return Over(
      title: 'Global Chat',
      child: page == null
          ? Center(child: _problem == null ? const Busy() : Text(_problem!, style: s.body.copyWith(color: s.warn)))
          : name == null || _naming
          ? _nickname(s, name)
          : Column(children: [
              _head(s, page, name),
              Expanded(child: _messages(s)),
              _field(s),
            ]),
    );
  }

  Widget _nickname(Skin s, String? now) => ListView(padding: const EdgeInsets.all(14), children: [
    Text('A public chat for everybody who has Claude HUD. Anybody can read it, and nobody checks who a nickname belongs to. '
        'A message is gone after 24 hours. No Claude reads it.', style: s.body),
    const SizedBox(height: 8),
    Text('This is the chat of your PC: once you have joined, Claude HUD there connects to the relay while it is open and '
        'passes on the messages of the last 24 hours to others. Settings on the PC, Secure Chat switches it off.', style: s.small),
    const SizedBox(height: 14),
    Text('Your nickname, 3 to 12 characters', style: s.body),
    const SizedBox(height: 6),
    Entry(_name, 'Nickname', plain: true, go: (_) => _join()),
    const SizedBox(height: 8),
    Row(children: [
      Press(now == null ? 'Join' : 'Take this name', _join),
      if (now != null) ...[const SizedBox(width: 6), Press('Cancel', () => setState(() => _naming = false))],
    ]),
  ]);

  Widget _head(Skin s, Json page, String name) => Padding(
    padding: const EdgeInsets.fromLTRB(12, 8, 12, 0),
    child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      Text(_problem ?? '${page['state']}',
          style: s.small.copyWith(color: _problem != null ? s.warn : s.tone('${page['tone']}'))),
      Row(children: [
        Expanded(child: Text('You are $name · no Claude reads it', style: s.small)),
        Press('Change name', () => setState(() {
          _name.text = name;
          _naming = true;
        }), small: true),
      ]),
      const SizedBox(height: 4),
      Box(line: s.warn, pad: const EdgeInsets.all(6), child: Text(_warning, style: s.small.copyWith(color: s.warn))),
    ]),
  );

  Widget _messages(Skin s) {
    if (_posts.isEmpty) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(20),
          child: Text('Nothing was said in the last 24 hours, or nobody who has it is here.', style: s.small),
        ),
      );
    }
    // From below: the newest is on screen, and stays so when one comes.
    return ListView.builder(
      reverse: true,
      padding: const EdgeInsets.all(12),
      itemCount: _posts.length + (_earlier ? 1 : 0),
      itemBuilder: (context, n) {
        if (n == _posts.length) {
          return Align(
            child: Press('Show earlier', () {
              _more++;
              _look();
            }, small: true),
          );
        }
        return _message(s, _posts[_posts.length - 1 - n]);
      },
    );
  }

  Widget _message(Skin s, Json p) {
    final mine = p['mine'] == true, votes = p['votes'] as int;
    final made = DateTime.fromMillisecondsSinceEpoch((p['made'] as int) * 1000);
    final at = '${made.hour.toString().padLeft(2, '0')}:${made.minute.toString().padLeft(2, '0')}';
    return Padding(
      key: ValueKey(p['post']),
      padding: const EdgeInsets.only(top: 6),
      child: Box(
        line: mine ? s.accent : s.line,
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Row(children: [
            Flexible(
              child: Text('${p['name']}',
                  style: s.body.copyWith(fontWeight: FontWeight.bold, color: mine ? s.accent : null)),
            ),
            const SizedBox(width: 8),
            Text('$at${p['edited'] == true ? ' · edited' : ''}', style: s.small),
          ]),
          const SizedBox(height: 2),
          // Never as Markdown, and no link in it can be tapped.
          SelectableText('${p['text']}', style: s.body),
          const SizedBox(height: 6),
          Wrap(spacing: 6, runSpacing: 6, children: [
            for (final r in (p['reactions'] as List).cast<Json>())
              Press('${r['emoji']} ${r['count']}', () => _do('global_react', {'post': p['post'], 'emoji': r['emoji']}),
                  on: r['own'] == true, small: true),
            Press('React', () => _react(p), small: true),
            if (mine) ...[
              Press('Edit', () => _edit(p), small: true),
              Press('Delete', () => _delete(p), small: true),
            ] else
              Press('Vote To Remove', p['voted'] == true ? null : () => _vote(p), small: true),
          ]),
          if (votes > 0)
            Text('$votes ${votes == 1 ? 'person has' : 'people have'} voted to remove this (3 removes it)',
                style: s.small.copyWith(color: s.warn)),
        ]),
      ),
    );
  }

  Widget _field(Skin s) => Padding(
    padding: const EdgeInsets.fromLTRB(12, 4, 12, 8),
    child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      if (_editing != null)
        Row(children: [
          Expanded(child: Text('Editing your message', style: s.small)),
          Press('Cancel', _stop, small: true),
        ]),
      Row(crossAxisAlignment: CrossAxisAlignment.end, children: [
        Expanded(child: Entry(_draft, 'Message to everybody', lines: 2, changed: (_) => setState(() {}))),
        const SizedBox(width: 6),
        Press(_editing == null ? 'Send' : 'Save',
            _draft.text.trim().isEmpty || _draft.text.runes.length > _longest ? null : _send),
      ]),
      Text('${_draft.text.trim().runes.length}/$_longest',
          style: s.small.copyWith(color: _draft.text.runes.length > _longest ? s.warn : s.dim)),
    ]),
  );
}
