/// The other pages: a new tab, search, changes, settings, adding this phone, and the lock.
library;

import 'dart:async';

import 'package:flutter/services.dart';
import 'package:local_auth/local_auth.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mobile_scanner/mobile_scanner.dart';

import 'items.dart';
import 'line.dart';
import 'look.dart';
import 'parts.dart';
import 'pc.dart';
import 'update.dart';

/// A field with the box of the look around it.
class Entry extends StatelessWidget {
  const Entry(this.text, this.hint, {super.key, this.go, this.changed, this.lines = 1, this.plain = false});
  final TextEditingController text;
  final String hint;
  final ValueChanged<String>? go, changed;
  final int lines;

  /// No sentence: no big letter, no corrections.
  final bool plain;

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    return Container(
      decoration: s.boxed(s.deep, s.line),
      padding: const EdgeInsets.symmetric(horizontal: 10),
      child: TextField(
        controller: text,
        style: s.body,
        minLines: lines,
        maxLines: lines == 1 ? 1 : 8,
        autocorrect: !plain,
        enableSuggestions: !plain,
        textCapitalization: plain ? TextCapitalization.none : TextCapitalization.sentences,
        textInputAction: go == null || lines > 1 ? null : TextInputAction.search,
        onSubmitted: go,
        onChanged: changed,
        decoration: InputDecoration(hintText: hint),
      ),
    );
  }
}

/// "New tab": Claude without a project, or one of the projects of the PC.
class NewTab extends StatefulWidget {
  const NewTab(this.pc, {super.key});
  final Pc pc;

  @override
  State<NewTab> createState() => _NewTabState();
}

class _NewTabState extends State<NewTab> {
  late final _words = TextEditingController(text: pc.draft.text);
  final _search = TextEditingController();
  List<Json>? _projects;
  bool _starts = false;

  Pc get pc => widget.pc;

  @override
  void initState() {
    super.initState();
    pc.reach.addListener(_load);
    _load();
  }

  @override
  void dispose() {
    pc.reach.removeListener(_load);
    _words.dispose();
    _search.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    if (pc.reach.value != Reach.there) return;
    try {
      final all = (await pc.ask('projects') as List).cast<Json>();
      if (mounted) setState(() => _projects = all);
    } on Refused {
      // Shown above: the PC can't be reached.
    }
  }

  Future<void> _open(String what, Json more) async {
    setState(() => _starts = true);
    final draft = pc.drafts[null];
    await attempt(context, () async {
      final key = await pc.ask(what, more) as int;
      if (what == 'chat') draft?.clear();
      pc.see(key);
    });
    if (mounted) setState(() => _starts = false);
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    final wanted = _search.text.trim().toLowerCase();
    final all = _projects?.where((p) => '${p['folder']}'.toLowerCase().contains(wanted)).toList();
    final there = pc.hub.list('tabs').map((t) => t['name']).toSet();
    return ListView(padding: const EdgeInsets.all(14), children: [
      Text('Chat with Claude', style: s.head),
      const SizedBox(height: 8),
      Entry(_words, 'Ask anything, without a project', lines: 3, changed: (t) => pc.drafts.putIfAbsent(null, Draft.new).text = t),
      const SizedBox(height: 8),
      Row(children: [
        Press('Start chat', _starts ? null : () => _open('chat', {'text': _words.text}), color: s.accent,
            about: 'Opens the chat tab. Earlier chats are in its list'),
        if (_starts) const Padding(padding: EdgeInsets.only(left: 12), child: Busy()),
      ]),
      const SizedBox(height: 26),
      Text('Open a project', style: s.head),
      const SizedBox(height: 8),
      Entry(_search, 'Search projects', plain: true, changed: (_) => setState(() {})),
      const SizedBox(height: 6),
      if (all == null)
        const Padding(padding: EdgeInsets.all(16), child: Align(alignment: Alignment.centerLeft, child: Busy()))
      else if (all.isEmpty)
        Text(wanted.isEmpty ? 'No projects yet' : 'Nothing found', style: s.body.copyWith(color: s.dim)),
      for (final p in all ?? const <Json>[])
        InkWell(
          onTap: _starts ? null : () => _open('open', {'folder': p['folder']}),
          child: Padding(
            padding: const EdgeInsets.symmetric(vertical: 9, horizontal: 4),
            child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
              Text('${p['name']}', style: s.body),
              Text('${p['folder']}${there.contains(p['name']) ? '  (open)' : ''}', style: s.small, maxLines: 1, overflow: TextOverflow.ellipsis),
            ]),
          ),
        ),
    ]);
  }
}

/// Words in the conversations, of this project or of all.
class Search extends StatefulWidget {
  const Search(this.pc, {super.key});
  final Pc pc;

  @override
  State<Search> createState() => _SearchState();
}

class _SearchState extends State<Search> {
  final _text = TextEditingController();
  List<Json>? _found;
  bool _all = false, _looks = false;
  int _n = 0;

  Pc get pc => widget.pc;

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  Future<void> _look() async {
    if (_text.text.trim().isEmpty) return;
    final n = ++_n;
    setState(() => _looks = true);
    await attempt(context, () async {
      final found = (await pc.ask('search', {'text': _text.text, 'all': _all}) as List).cast<Json>();
      if (mounted && n == _n) setState(() => _found = found);
    });
    if (mounted && n == _n) setState(() => _looks = false);
  }

  /// One of another project opens in its own tab.
  Future<void> _open(Json hit) async {
    final done = await attempt(context, () async {
      if (hit['own'] != true) {
        final name = hit['project'];
        final tab = pc.hub.list('tabs').where((t) => t['name'] == name).firstOrNull;
        var key = tab?['key'] as int?;
        if (key == null) {
          final all = (await pc.ask('projects') as List).cast<Json>().where((p) => p['name'] == name).toList();
          if (all.length != 1) throw Refused('Open "$name" first, then search there');
          key = await pc.ask('open', {'folder': all.single['folder']}) as int;
        }
        pc.see(key);
      }
      // A project that was just opened has not read its conversations yet.
      for (var n = 0; ; n++) {
        try {
          await pc.ask('resume', {'id': hit['id']});
          return;
        } on Refused {
          if (n == 8 || hit['own'] == true) rethrow;
          await Future<void>.delayed(const Duration(milliseconds: 500));
        }
      }
    });
    if (done && mounted) Navigator.pop(context);
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin, found = _found;
    Widget scope(String name, bool all) => Press(name, () {
      setState(() => _all = all);
      _look();
    }, on: _all == all, small: true);
    return Over(
      title: 'Search',
      child: ListView(padding: const EdgeInsets.all(12), children: [
        Entry(_text, 'Search', plain: true, go: (_) => _look()),
        const SizedBox(height: 8),
        Row(children: [
          scope('This project', false),
          const SizedBox(width: 6),
          scope('All projects', true),
          if (_looks) const Padding(padding: EdgeInsets.only(left: 12), child: Busy()),
        ]),
        const SizedBox(height: 8),
        if (found != null && found.isEmpty && !_looks) Text('Nothing found', style: s.body.copyWith(color: s.dim)),
        for (final h in found ?? const <Json>[])
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: InkWell(
              onTap: () => _open(h),
              child: Box(
                child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                  Text('${h['own'] == true ? '' : '${h['project']}: '}${h['title']}', style: s.body, maxLines: 1, overflow: TextOverflow.ellipsis),
                  Text.rich(
                    TextSpan(children: [
                      TextSpan(text: '${h['before']}'),
                      TextSpan(text: '${h['hit']}', style: TextStyle(color: s.accent, fontWeight: FontWeight.w700)),
                      TextSpan(text: '${h['after']}'),
                    ]),
                    style: s.small,
                    maxLines: 3,
                    overflow: TextOverflow.ellipsis,
                  ),
                  if ((h['count'] as int? ?? 0) > 1) Text('${h['count']} times', style: s.small),
                ]),
              ),
            ),
          ),
      ]),
    );
  }
}

/// All changed files since the last commit.
class Changes extends StatefulWidget {
  const Changes(this.pc, {super.key});
  final Pc pc;

  @override
  State<Changes> createState() => _ChangesState();
}

class _ChangesState extends State<Changes> {
  List<Json>? _files;
  String? _why;
  final _open = <String>{};

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() => _files = _why = null);
    try {
      final files = (await widget.pc.ask('diff') as List).cast<Json>();
      if (mounted) setState(() => _files = files);
    } on Refused catch (e) {
      if (mounted) setState(() => _why = e.why);
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin, files = _files;
    return Over(
      title: 'Changes',
      actions: [Press('Refresh', _load, small: true)],
      child: _why != null
          ? Padding(padding: const EdgeInsets.all(14), child: Text(_why!, style: s.body))
          : files == null
          ? const Center(child: Busy(size: 24))
          : files.isEmpty
          ? Padding(padding: const EdgeInsets.all(14), child: Text('Nothing has changed since the last commit.', style: s.body))
          : ListView.builder(
              padding: const EdgeInsets.all(12),
              itemCount: files.length,
              itemBuilder: (context, n) => _file(s, files[n]),
            ),
    );
  }

  Widget _file(Skin s, Json f) {
    final path = '${f['path']}', open = _open.contains(path);
    final lines = (f['lines'] as List).cast<List<dynamic>>();
    final more = f['more'] as int? ?? 0;
    final note = f['note'] as String? ?? (lines.isEmpty ? 'No lines changed' : null);
    return Padding(
      padding: const EdgeInsets.only(bottom: 8),
      child: Box(
        pad: const EdgeInsets.fromLTRB(2, 2, 8, 4),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Fold(
            open: open,
            tap: () => setState(() => open ? _open.remove(path) : _open.add(path)),
            title: Text.rich(
              TextSpan(children: [
                TextSpan(text: '$path  '),
                TextSpan(text: '+${f['plus']} ', style: TextStyle(color: s.good)),
                TextSpan(text: '-${f['minus']}', style: TextStyle(color: s.bad)),
                if (f['kind'] != 'Changed') TextSpan(text: '  ${f['kind']}', style: TextStyle(color: s.dim)),
              ]),
              style: s.body.copyWith(fontSize: 14),
            ),
          ),
          if (open) ...[
            if (note != null) Padding(padding: const EdgeInsets.all(8), child: Text(note, style: s.small)),
            if (lines.isNotEmpty) Lines([for (final l in lines) ('${l[0]}', '${l[2]}')]),
            if (more > 0) Padding(padding: const EdgeInsets.all(8), child: Text('$more more lines are on the PC', style: s.small)),
          ],
        ]),
      ),
    );
  }
}

/// The PCs of this phone; a tap goes over to another.
class Pcs extends StatelessWidget {
  const Pcs(this.pc, {super.key});
  final Pc pc;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: 6),
    child: Wrap(spacing: 6, runSpacing: 6, children: [
      for (final p in pc.pcs.value) Press(p.name, () => pc.turnTo(p), on: p == pc.now, small: true),
    ]),
  );
}

/// The few things that are this phone's own.
class Settings extends StatelessWidget {
  const Settings(this.pc, {super.key});
  final Pc pc;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([pc.look, pc.lock, pc.stay, pc.reach, pc.hub, pc.pcs, flatJarvis, flatClawd, flatCyber, pc.updates.on, pc.updates.every, pc.updates.found, pc.updates.says, pc.updates.busy, pc.tab]),
    builder: (context, _) {
      final s = context.skin;
      final there = pc.reach.value == Reach.there;
      Widget title(String t) => Padding(padding: const EdgeInsets.only(top: 18, bottom: 8), child: Text(t, style: s.small.copyWith(color: s.accent)));
      return Over(
        title: 'Settings',
        child: ListView(padding: const EdgeInsets.fromLTRB(14, 0, 14, 14), children: [
          title('THEME'),
          // Each has its place, however wide the letters of a look are: nothing moves under the finger.
          for (final two in const [[null, Look.jarvis], [Look.terminal, Look.night]])
            Padding(
              padding: const EdgeInsets.only(bottom: 6),
              child: SizedBox(
                height: 44,
                child: Row(crossAxisAlignment: CrossAxisAlignment.stretch, spacing: 6, children: [
                  for (final l in two)
                    Expanded(child: Press(l?.title ?? 'As on the PC', () => pc.wear(l), on: pc.ownLook == l, small: true)),
                ]),
              ),
            ),
          if (pc.look.value == Look.jarvis)
            SizedBox(
              height: 44,
              child: Row(crossAxisAlignment: CrossAxisAlignment.stretch, spacing: 6, children: [
                for (final flat in const [false, true])
                  Expanded(child: Press(flat ? 'Jarvis in 2D' : 'Jarvis in 3D', () => pc.flatWith(flat), on: flatJarvis.value == flat, small: true)),
              ]),
            ),
          if (pc.look.value == Look.terminal)
            SizedBox(
              height: 44,
              child: Row(crossAxisAlignment: CrossAxisAlignment.stretch, spacing: 6, children: [
                for (final flat in const [false, true])
                  Expanded(child: Press(flat ? 'Clawd in 2D' : 'Clawd in 3D', () => pc.flatClawdWith(flat), on: flatClawd.value == flat, small: true)),
              ]),
            ),
          if (pc.look.value == Look.night)
            SizedBox(
              height: 44,
              child: Row(crossAxisAlignment: CrossAxisAlignment.stretch, spacing: 6, children: [
                for (final flat in const [false, true])
                  Expanded(child: Press(flat ? 'Cyber in 2D' : 'Cyber in 3D', () => pc.flatCyberWith(flat), on: flatCyber.value == flat, small: true)),
              ]),
            ),
          title(pc.pcs.value.length > 1 ? 'PCS' : 'PC'),
          pc.pcs.value.length > 1 ? Pcs(pc) : Text(pc.name, style: s.body),
          Text(!there ? "Can't be reached" : pc.way.isEmpty ? 'Connected' : 'Connected: ${pc.way.toLowerCase()}', style: s.small.copyWith(color: there ? s.good : s.warn)),
          const SizedBox(height: 8),
          Wrap(spacing: 6, runSpacing: 6, children: [
            Press('Add another PC', () => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => Pairing(pc))), small: true),
            Press('Remove this PC', () async {
              final gone = pc.now;
              if (gone == null) return;
              final yes = await sure(context, 'Remove ${gone.name}?', const [
                ('This phone forgets the PC. To use it again, add it again with a new code. Remove the phone on the PC too: '
                    'Settings, Phone.', null),
              ], 'Remove', color: s.bad);
              if (!yes || !context.mounted) return;
              Navigator.of(context).popUntil((r) => r.isFirst);
              await pc.forget(gone);
            }, color: s.bad, small: true),
          ]),
          // The PC says how it has it. An older one says nothing, and then there is nothing to choose.
          if (pc.tab['idle_send'] case final bool idle) ...[
            title('MESSAGES'),
            Wrap(spacing: 6, runSpacing: 6, children: [
              for (final on in const [true, false])
                Press(on ? 'Send "When idle"' : 'Off', there ? () => attempt(context, () => pc.ask('idle_send', {'on': on})) : null,
                    on: idle == on, small: true),
            ]),
            const SizedBox(height: 6),
            Text('Off: a message interrupts Claude while it works, which is inefficient.', style: s.small.copyWith(color: s.warn)),
            const SizedBox(height: 4),
            Text('A setting of the PC, for all its projects.', style: s.small),
          ],
          title('LOCK'),
          Wrap(spacing: 6, children: [
            Press('Ask for fingerprint or PIN', () => pc.lockWith(true), on: pc.lock.value, small: true),
            Press('Off', () async {
              // Whoever has the unlocked phone in hand must not switch it off.
              if (!pc.lock.value || await unlock()) pc.lockWith(false);
            }, on: !pc.lock.value, small: true),
          ]),
          const SizedBox(height: 6),
          Text('When the app opens, and after a minute in the background.', style: s.small),
          title('IN THE BACKGROUND'),
          Wrap(spacing: 6, children: [
            Press('Stay connected and notify me', () async {
              if (await pc.askToStay?.call() ?? false) return;
              if (!context.mounted) return;
              ScaffoldMessenger.of(context).showSnackBar(const SnackBar(
                content: Text('Android does not let this app notify you. Allow it in the settings of the phone: Apps, Claude HUD, Notifications.'),
              ));
            }, on: pc.stay.value == true, small: true),
            Press('Off', () => pc.stayWith(false), on: pc.stay.value != true, small: true),
          ]),
          const SizedBox(height: 6),
          Text('While you use another app, a notification says when Claude has a question. It needs some battery. '
              'Swiping the app away ends it.', style: s.small),
          title('VERSION'),
          Text('Claude HUD on the PC: ${pc.hub['version'] ?? '–'}', style: s.body),
          Text('This app: ${pc.updates.version}', style: s.body),
          const SizedBox(height: 8),
          Wrap(spacing: 6, runSpacing: 6, children: [
            Press('Look for updates', () => pc.updates.lookWith(true), on: pc.updates.on.value, small: true),
            Press('Off', () => pc.updates.lookWith(false), on: !pc.updates.on.value, small: true),
          ]),
          const SizedBox(height: 6),
          Wrap(spacing: 6, runSpacing: 6, children: [
            for (final n in Updates.often)
              Press(n == 0 ? 'Only when the app starts' : n == 60 ? 'Every hour' : '$n minutes',
                  pc.updates.on.value ? () => pc.updates.lookEvery(n) : null, on: pc.updates.every.value == n, small: true),
          ]),
          const SizedBox(height: 6),
          Text('While the app is in front, it asks GitHub this often whether a newer one is out. Nothing is installed without your tap, and only '
              'after Claude on the PC has read what changed.', style: s.small),
          const SizedBox(height: 8),
          Wrap(spacing: 6, runSpacing: 6, children: [
            Press('Check now', () => pc.updates.look(asked: true), small: true),
            if (pc.updates.found.value != null)
              Press('Get ${pc.updates.found.value!.version} now!', pc.updates.busy.value ? null : pc.updates.install, small: true),
          ]),
          if (pc.updates.says.value != null) Text(pc.updates.says.value!, style: s.small),
        ]),
      );
    },
  );
}

/// The settings of the project on screen. The PC says which there are, what they are called and what can be chosen.
class ProjectSettings extends StatefulWidget {
  const ProjectSettings(this.pc, {super.key});
  final Pc pc;

  @override
  State<ProjectSettings> createState() => _ProjectSettingsState();
}

class _ProjectSettingsState extends State<ProjectSettings> {
  Json? _all;
  String? _why;
  Timer? _again;
  int _looks = 0, _n = 0;
  final _texts = <String, TextEditingController>{};

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _again?.cancel();
    for (final t in _texts.values) {
      t.dispose();
    }
    super.dispose();
  }

  Future<void> _load() async {
    final n = ++_n;
    try {
      final all = await widget.pc.ask('settings', {'look': _looks == 0}) as Json;
      if (!mounted || n != _n) return;
      setState(() => _all = all);
      // The PC first asks Claude which skills there are.
      if (all['reading'] == true && ++_looks < 20) _again = Timer(const Duration(seconds: 1), _load);
    } on Refused catch (e) {
      if (mounted && n == _n) setState(() => _why = e.why);
    }
  }

  Future<void> _set(String id, String value) => attempt(context, () async {
    final n = ++_n;
    _again?.cancel();
    final all = await widget.pc.ask('set', {'id': id, 'value': value}) as Json;
    if (!mounted || n != _n) return;
    setState(() => _all = all);
    if (all['reading'] == true) _load();
  });

  @override
  Widget build(BuildContext context) => ListenableBuilder(listenable: widget.pc.tab, builder: (context, _) => _page(context));

  Widget _page(BuildContext context) {
    final s = context.skin, all = _all;
    final rows = <Widget Function()>[
      if (all != null)
        for (final g in (all['groups'] as List).cast<Json>()) ...[
          () => Padding(
            padding: const EdgeInsets.only(top: 18, bottom: 8),
            child: Text('${g['title']}', style: s.small.copyWith(color: s.accent)),
          ),
          if (g['about'] != null) () => Padding(padding: const EdgeInsets.only(bottom: 10), child: Text('${g['about']}', style: s.small)),
          if (g['title'] == 'SKILLS' && all['reading'] == true)
            () => Align(alignment: Alignment.centerLeft, child: _looks < 20 ? const Busy(size: 18) : Text('Claude did not say which there are.', style: s.small)),
          for (final r in (g['rows'] as List).cast<Json>()) () => _row(s, r),
        ],
    ];
    return Over(
      title: 'Settings of ${widget.pc.tab['name'] ?? 'this project'}',
      child: _why != null
          ? Padding(padding: const EdgeInsets.all(14), child: Text(_why!, style: s.body))
          : all == null
          ? const Center(child: Busy(size: 24))
          : ListView.builder(
              padding: const EdgeInsets.fromLTRB(14, 0, 14, 14),
              itemCount: rows.length,
              itemBuilder: (context, n) => rows[n](),
            ),
    );
  }

  Widget _row(Skin s, Json r) {
    final id = r['id'] as String, about = '${r['about'] ?? ''}';
    return Padding(
      key: ValueKey(id),
      padding: const EdgeInsets.only(bottom: 14),
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        Text('${r['name']}', style: s.body),
        if (about.isNotEmpty) Text(about, style: s.small, maxLines: 5, overflow: TextOverflow.ellipsis),
        const SizedBox(height: 6),
        if (r.containsKey('text')) _text(s, id, r) else Wrap(spacing: 6, runSpacing: 6, children: [
          for (final c in (r['choices'] as List).cast<Json>())
            Press('${c['name']}', () => _set(id, c['value'] as String), on: c['value'] == r['value'], small: true),
        ]),
      ]),
    );
  }

  Widget _text(Skin s, String id, Json r) {
    final typed = _texts.putIfAbsent(id, () => TextEditingController(text: '${r['text']}'));
    return Row(children: [
      Expanded(
        child: TextField(
          controller: typed,
          style: s.body,
          maxLength: 60,
          decoration: InputDecoration(hintText: '${r['hint'] ?? ''}', isDense: true, counterText: ''),
          onSubmitted: (text) => _set(id, text),
        ),
      ),
      const SizedBox(width: 6),
      ListenableBuilder(
        listenable: typed,
        builder: (context, _) => Press('Save', typed.text.trim() == r['text'] ? null : () => _set(id, typed.text), small: true),
      ),
    ]);
  }
}

/// Whether the owner has shown that it is them. A phone without any lock has nothing to ask for.
Future<bool> unlock() async {
  final auth = LocalAuthentication();
  try {
    if (!await auth.isDeviceSupported()) return true;
    return await auth.authenticate(localizedReason: 'Open Claude HUD', persistAcrossBackgrounding: true);
  } on LocalAuthException catch (e) {
    return e.code == LocalAuthExceptionCode.noCredentialsSet;
  }
}

class Locked extends StatelessWidget {
  const Locked(this.open, {super.key});
  final VoidCallback open;

  @override
  Widget build(BuildContext context) => Scaffold(
    body: Center(
      child: Column(mainAxisSize: MainAxisSize.min, children: [
        const Figure(mood: 'Asking', size: 180),
        const SizedBox(height: 24),
        Press('Unlock', open, color: context.skin.accent, icon: Icons.fingerprint),
      ]),
    ),
  );
}

/// Adds this phone: the code from the PC, then the same number on both.
class Pairing extends StatefulWidget {
  const Pairing(this.pc, {super.key, this.line});
  final Pc pc;

  /// For tests.
  final Talks? Function(Json what, void Function(Json) hear)? line;

  @override
  State<Pairing> createState() => _PairingState();
}

class _PairingState extends State<Pairing> {
  final _code = TextEditingController(), _name = TextEditingController(text: 'My phone');
  Talks? _line;
  Json? _peer;
  String? _number, _why;
  bool _scans = false, _calls = false, _yes = false, _again = false;

  @override
  void dispose() {
    _line?.end();
    _code.dispose();
    _name.dispose();
    super.dispose();
  }

  void _start(String code) {
    if (_calls) return;
    _line?.end();
    setState(() {
      _scans = _yes = _again = false;
      _calls = true;
      _number = _peer = _why = null;
    });
    _line = (widget.line ?? Line.start)({'code': code.trim()}, _news);
    if (_line == null) {
      setState(() {
        _calls = false;
        _why = 'This is not a code of Claude HUD.';
      });
    }
  }

  /// Both have said yes: the PC lets this phone in.
  void _done(Json peer) {
    _line?.end();
    _line = null;
    final to = Navigator.of(context);
    widget.pc.meet(peer);
    // Over the settings, if it is not the first PC.
    to.popUntil((r) => r.isFirst);
  }

  /// As one that is known, until the PC has said yes too.
  void _callAgain() {
    _again = true;
    _line = (widget.line ?? Line.start)({'peer': _peer}, _news);
  }

  void _news(Json v) {
    if (!mounted) return;
    switch (v['t']) {
      case 'there' when _yes && _peer != null:
        _done(_peer!);
      case 'gone' || 'failed' when _number != null && _peer != null:
        // Android cuts the line when another app is in front, for example to tell somebody at the PC the number: also before
        // the yes here. The number stays.
        if (_again) return;
        _line?.end();
        _line = null;
        if (_yes) _callAgain();
      case 'number':
        setState(() {
          _number = '${v['number']}';
          _peer = v['peer'] as Json;
        });
      case 'heard' when (v['what'] as Json)['t'] == 'paired':
        final peer = _peer;
        if (peer != null && _yes) _done(peer);
      case 'failed' || 'gone':
        _line?.end();
        _line = null;
        setState(() {
          _calls = false;
          _number = null;
          _why = v['why'] as String? ?? 'The PC has ended it. Make a new code there.';
        });
    }
  }

  void _stop() {
    _line?.end();
    _line = null;
    setState(() {
      _calls = _yes = _again = false;
      _number = null;
    });
  }

  @override
  Widget build(BuildContext context) {
    final s = context.skin;
    final Widget inside;
    if (_number case final number?) {
      inside = Column(children: [
        Text('Does the PC show the same number?', style: s.head, textAlign: TextAlign.center),
        const SizedBox(height: 20),
        Text(number, style: s.head.copyWith(fontSize: 40, letterSpacing: 4, color: s.strong)),
        const SizedBox(height: 10),
        Press('Copy the number', () => Clipboard.setData(ClipboardData(text: number)), small: true),
        const SizedBox(height: 20),
        if (_yes) ...[
          const Busy(size: 22),
          const SizedBox(height: 12),
          Text('Now say yes on the PC too. You can leave this app meanwhile.', style: s.body),
          const SizedBox(height: 16),
          Press('Cancel', _stop),
        ] else ...[
          Entry(_name, 'Name of this phone'),
          const SizedBox(height: 16),
          Row(children: [
            Expanded(child: Press('Yes, the same', () {
              final name = _name.text.trim();
              final said = _line?.say({'t': 'yes', 'name': name.isEmpty ? 'Phone' : name}) ?? false;
              setState(() => _yes = true);
              if (!said) {
                _line?.end();
                _callAgain();
              }
            }, color: s.good)),
            const SizedBox(width: 10),
            Expanded(child: Press('No', _stop, color: s.bad)),
          ]),
        ],
      ]);
    } else if (_calls) {
      inside = Column(children: [
        const Busy(size: 26),
        const SizedBox(height: 14),
        Text('Calling the PC…', style: s.body),
        const SizedBox(height: 14),
        Press('Cancel', _stop),
      ]);
    } else {
      inside = Column(children: [
        Text('Add this phone to Claude HUD', style: s.head, textAlign: TextAlign.center),
        const SizedBox(height: 10),
        Text('On the PC: Settings, Phone. Switch it on there and press "Add a phone". Both have to be in the same network or in Tailscale, or the PC uses a relay.',
            style: s.body, textAlign: TextAlign.center),
        const SizedBox(height: 18),
        if (_scans)
          SizedBox(
            height: 300,
            child: ClipPath(
              clipper: ShapeBorderClipper(shape: s.box(null)),
              child: MobileScanner(
                onDetect: (all) {
                  final code = all.barcodes.map((b) => b.rawValue).nonNulls.firstOrNull;
                  if (code != null) _start(code);
                },
                errorBuilder: (context, e) => Center(
                  child: Text(
                    e.errorCode == MobileScannerErrorCode.permissionDenied
                        ? 'The camera is not allowed. Paste the code instead.'
                        : 'The camera does not work here. Paste the code instead.',
                    style: s.body,
                    textAlign: TextAlign.center,
                  ),
                ),
              ),
            ),
          )
        else
          Press('Scan the code', () => setState(() => _scans = true), color: s.accent, icon: Icons.qr_code_scanner),
        const SizedBox(height: 18),
        Entry(_code, 'Or paste the code here', plain: true, go: _start, changed: (_) => setState(() {})),
        const SizedBox(height: 8),
        Press('Go on', _code.text.trim().isEmpty ? null : () => _start(_code.text)),
        if (_why != null)
          Padding(
            padding: const EdgeInsets.only(top: 14),
            child: Text(_why!, style: s.body.copyWith(color: s.warn), textAlign: TextAlign.center),
          ),
      ]);
    }
    return Scaffold(
      body: SafeArea(
        child: Center(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(22),
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 460),
              child: Column(children: [
                Figure(mood: _number != null ? 'Asking' : _calls ? 'Waiting' : 'Idle', size: 150),
                const SizedBox(height: 22),
                inside,
              ]),
            ),
          ),
        ),
      ),
    );
  }
}
