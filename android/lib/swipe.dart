/// A swipe across the chat opens a panel from the side it comes from, and a swipe back closes it.
library;

import 'package:material_ui/material_ui.dart';

/// So far or so fast a finger has to go sideways.
const _far = 60.0, _fast = 300.0;

/// Tells which way a finger swiped. What scrolls sideways by itself, as a code block, keeps its swipe.
class Swipe extends StatefulWidget {
  const Swipe({super.key, this.right, this.left, required this.child});

  /// A swipe from left to right, and one from right to left.
  final VoidCallback? right, left;
  final Widget child;

  @override
  State<Swipe> createState() => _SwipeState();
}

class _SwipeState extends State<Swipe> {
  double _gone = 0;

  void _end(DragEndDetails d) {
    final speed = d.primaryVelocity ?? 0;
    if (_gone > _far || speed > _fast && _gone > 0) widget.right?.call();
    if (_gone < -_far || speed < -_fast && _gone < 0) widget.left?.call();
  }

  @override
  Widget build(BuildContext context) {
    final on = widget.right != null || widget.left != null;
    return GestureDetector(
      behavior: HitTestBehavior.translucent,
      onHorizontalDragStart: on ? (_) => _gone = 0 : null,
      onHorizontalDragUpdate: on ? (d) => _gone += d.primaryDelta ?? 0 : null,
      onHorizontalDragEnd: on ? _end : null,
      child: widget.child,
    );
  }
}

/// A panel that slides in from a side. `keep`: once opened it stays as it was while it is shut.
class Slid extends StatefulWidget {
  const Slid({super.key, required this.open, required this.fromLeft, this.keep = false, required this.child});
  final bool open, fromLeft, keep;
  final Widget child;

  @override
  State<Slid> createState() => _SlidState();
}

class _SlidState extends State<Slid> with SingleTickerProviderStateMixin {
  late final _moves = AnimationController(vsync: this, duration: const Duration(milliseconds: 200), value: widget.open ? 1 : 0);
  late bool _was = widget.open;

  @override
  void didUpdateWidget(Slid old) {
    super.didUpdateWidget(old);
    _was = _was || widget.open;
    if (widget.open != old.open) widget.open ? _moves.forward() : _moves.reverse();
  }

  @override
  void dispose() {
    _moves.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => AnimatedBuilder(
    animation: _moves,
    builder: (context, _) {
      final shut = _moves.isDismissed && !widget.open;
      if (shut && !(widget.keep && _was)) return const SizedBox.shrink();
      return Offstage(
        offstage: shut,
        child: SlideTransition(
          position: _moves.drive(Tween(begin: Offset(widget.fromLeft ? -1 : 1, 0), end: Offset.zero)),
          child: widget.child,
        ),
      );
    },
  );
}
