import 'dart:math' as math;

import 'package:flutter_svg/flutter_svg.dart';
import 'package:material_ui/material_ui.dart';

import 'device_setup_state.dart';

class DeviceSetupStepView extends StatelessWidget {
  const DeviceSetupStepView({
    required this.step,
    required this.selectedRoom,
    required this.breathScale,
    required this.breathOpacity,
    required this.scanController,
    required this.searchComplete,
    required this.canAdvance,
    required this.onPrimaryAction,
    required this.onSearchAgain,
    required this.onRoomSelected,
    super.key,
  });

  final DeviceSetupStep step;
  final SetupRoom? selectedRoom;
  final Animation<double> breathScale;
  final Animation<double> breathOpacity;
  final AnimationController scanController;
  final bool searchComplete;
  final bool canAdvance;
  final VoidCallback onPrimaryAction;
  final VoidCallback onSearchAgain;
  final ValueChanged<SetupRoom> onRoomSelected;

  static const _titleColor = Color(0xFF151C25);
  static const _bodyColor = Color(0xFF3D4948);

  static const _rooms = [
    (
      SetupRoom.office,
      'Biurko / Gabinet',
      'Jasna głowa i skupienie',
      Icons.computer_rounded,
    ),
    (
      SetupRoom.bedroom,
      'Sypialnia',
      'Spokojny sen i poranek',
      Icons.bed_rounded,
    ),
    (
      SetupRoom.livingRoom,
      'Pokój dzienny',
      'Swoboda dla domowników',
      Icons.weekend_rounded,
    ),
    (
      SetupRoom.kidsRoom,
      'Pokój dziecka',
      'Delikatne warunki powietrza',
      Icons.child_care_rounded,
    ),
  ];

  @override
  Widget build(BuildContext context) {
    final size = MediaQuery.sizeOf(context);
    final compact = size.height < 720;
    final horizontalPadding = size.width < 380 ? 24.0 : 32.0;

    return MediaQuery(
      data: MediaQuery.of(context).copyWith(
        textScaler: MediaQuery.textScalerOf(context)
            .clamp(minScaleFactor: 1, maxScaleFactor: 1.15),
      ),
      child: Padding(
        padding: EdgeInsets.fromLTRB(
          horizontalPadding,
          compact ? 20 : 32,
          horizontalPadding,
          compact ? 28 : 36,
        ),
        child: LayoutBuilder(
          builder: (context, constraints) {
            final descriptionSize = constraints.maxHeight < 650
                ? (compact ? 14.0 : 16.0)
                : (compact ? 15.0 : 18.0);
            final artworkHeight = step == DeviceSetupStep.selectRoom
                ? (constraints.maxHeight * 0.145).clamp(82.0, 118.0)
                : (constraints.maxHeight * 0.31).clamp(145.0, 280.0);

            return Center(
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 520),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    _masthead(),
                    SizedBox(height: compact ? 10 : 18),
                    Expanded(
                      child: SingleChildScrollView(
                        physics: const BouncingScrollPhysics(),
                        padding: const EdgeInsets.only(bottom: 20),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            if (step != DeviceSetupStep.selectRoom)
                              SizedBox(
                                height: artworkHeight,
                                child: Center(
                                  child: AnimatedSwitcher(
                                    duration: const Duration(milliseconds: 420),
                                    switchInCurve: Curves.easeOutCubic,
                                    switchOutCurve: Curves.easeOutCubic,
                                    transitionBuilder: (child, animation) =>
                                        FadeTransition(
                                          opacity: animation,
                                          child: SlideTransition(
                                            position:
                                                Tween<Offset>(
                                                  begin: const Offset(0, 0.035),
                                                  end: Offset.zero,
                                                ).animate(
                                                  CurvedAnimation(
                                                    parent: animation,
                                                    curve: Curves.easeOutCubic,
                                                  ),
                                                ),
                                            child: child,
                                          ),
                                        ),
                                    child: KeyedSubtree(
                                      key: ValueKey(step),
                                      child: _illustration(),
                                    ),
                                  ),
                                ),
                              ),
                            SizedBox(height: compact ? 12 : 18),
                            AnimatedSwitcher(
                              duration: const Duration(milliseconds: 360),
                              switchInCurve: Curves.easeOutCubic,
                              switchOutCurve: Curves.easeOutCubic,
                              transitionBuilder: (child, animation) =>
                                  FadeTransition(
                                    opacity: animation,
                                    child: SlideTransition(
                                      position:
                                          Tween<Offset>(
                                            begin: const Offset(0, 0.035),
                                            end: Offset.zero,
                                          ).animate(
                                            CurvedAnimation(
                                              parent: animation,
                                              curve: Curves.easeOutCubic,
                                            ),
                                          ),
                                      child: child,
                                    ),
                                  ),
                              child: _heading(
                                compact,
                                descriptionSize,
                                key: ValueKey(step),
                              ),
                            ),
                            if (step == DeviceSetupStep.selectRoom) ...[
                              SizedBox(height: compact ? 12 : 18),
                              _roomList(compact),
                            ],
                            if (step == DeviceSetupStep.searching)
                              _searchStatus(compact),
                            if (step == DeviceSetupStep.confirmDevice)
                              _deviceCard(compact),
                            if (step == DeviceSetupStep.connected)
                              _connectedStatus(),
                            if (step == DeviceSetupStep.summary)
                              _summaryStatus(),
                          ],
                        ),
                      ),
                    ),
                    if (step != DeviceSetupStep.searching)
                      _primaryButton(compact),
                    if (step == DeviceSetupStep.confirmDevice) ...[
                      const SizedBox(height: 8),
                      _textButton('Wybierz ponownie', onSearchAgain),
                    ],
                  ],
                ),
              ),
            );
          },
        ),
      ),
    );
  }

  Widget _masthead() {
    final index = step.index + 1;
    final label = switch (step) {
      DeviceSetupStep.searching => 'ZACZYNAMY SPOKOJNIE',
      DeviceSetupStep.confirmDevice => 'TWOJA PRZESTRZEŃ',
      DeviceSetupStep.connected => 'PIERWSZY KROK GOTOWY',
      DeviceSetupStep.selectRoom => 'WYBIERZ SWOJE MIEJSCE',
      DeviceSetupStep.summary => 'CHWILA DLA CIEBIE',
    };

    return Row(
      children: [
        Container(
          width: 34,
          height: 34,
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            color: Colors.white.withValues(alpha: 0.78),
            border: Border.all(color: const Color(0xFFD1EDE6)),
          ),
          alignment: Alignment.center,
          child: Text(
            index.toString().padLeft(2, '0'),
            style: const TextStyle(
              color: Color(0xFF0D8075),
              fontSize: 11,
              fontWeight: FontWeight.w700,
            ),
          ),
        ),
        const SizedBox(width: 12),
        Expanded(
          child: Text(
            label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: const TextStyle(
              color: Color(0xFF4D7772),
              fontSize: 10,
              fontWeight: FontWeight.w700,
              letterSpacing: 1,
            ),
          ),
        ),
        const SizedBox(width: 10),
        Row(
          children: List<Widget>.generate(DeviceSetupStep.values.length, (i) {
            final active = i == step.index;
            return AnimatedContainer(
              duration: const Duration(milliseconds: 280),
              curve: Curves.easeOutCubic,
              width: active ? 17 : 5,
              height: 5,
              margin: const EdgeInsets.only(left: 4),
              decoration: BoxDecoration(
                color: active
                    ? const Color(0xFF0D9488)
                    : const Color(0xFFA9D8CD),
                borderRadius: BorderRadius.circular(8),
              ),
            );
          }),
        ),
      ],
    );
  }

  Widget _heading(bool compact, double descriptionSize, {Key? key}) => Column(
    key: key,
    crossAxisAlignment: CrossAxisAlignment.start,
    children: [
      Text(
        _title(),
        textAlign: TextAlign.left,
        style: TextStyle(
          color: _titleColor,
          fontSize: compact ? 23 : 27,
          fontWeight: FontWeight.w700,
          height: 1.25,
          letterSpacing: -0.45,
        ),
      ),
      SizedBox(height: compact ? 10 : 14),
      Text(
        _description(),
        textAlign: TextAlign.left,
        style: TextStyle(
          color: _bodyColor,
          fontSize: descriptionSize,
          height: 1.52,
        ),
      ),
    ],
  );

  String _title() => switch (step) {
    DeviceSetupStep.searching => 'Szukam Twojego czujnika…',
    DeviceSetupStep.confirmDevice => 'Przygotuj swój czujnik',
    DeviceSetupStep.connected => 'Pierwszy krok za Tobą',
    DeviceSetupStep.selectRoom => 'Wybierz swoją przestrzeń',
    DeviceSetupStep.summary => 'Gotowe na więcej spokoju.',
  };

  String _description() => switch (step) {
    DeviceSetupStep.searching => 'Sprawdzam, czy czujnik jest już w Twojej sieci. Za chwilę będzie gotowy do dalszej konfiguracji.',
    DeviceSetupStep.confirmDevice => 'Przygotuj urządzenie w swoim otoczeniu. Konfigurację możesz przejść bez pośpiechu.',
    DeviceSetupStep.connected => 'Została już tylko chwila. Wybierz przestrzeń, a podpowiedzi lepiej wpiszą się w Twój dzień.',
    DeviceSetupStep.selectRoom =>
      'Dopasujemy spokojne wskazówki do rytmu Twojego domu.',
    DeviceSetupStep.summary => 'System ma wspierać Twój komfort w tle, bez dokładania kolejnych rzeczy do zapamiętania.',
  };

  Widget _illustration() {
    if (step == DeviceSetupStep.searching) return _searchIllustration();

    final asset = switch (step) {
      DeviceSetupStep.searching => 'step_1_searching.svg',
      DeviceSetupStep.confirmDevice => 'step_2_found.svg',
      DeviceSetupStep.connected => 'step_3_connected.svg',
      DeviceSetupStep.selectRoom => 'step_4_room.svg',
      DeviceSetupStep.summary => 'step_5_ready.svg',
    };
    return AnimatedBuilder(
      animation: breathScale,
      builder: (context, child) => FadeTransition(
        opacity: breathOpacity,
        child: ScaleTransition(scale: breathScale, child: child),
      ),
      child: SvgPicture.asset(
        'assets/images/device_setup/$asset',
        fit: BoxFit.contain,
        height: double.infinity,
        width: double.infinity,
      ),
    );
  }

  Widget _searchIllustration() => AnimatedBuilder(
    animation: scanController,
    builder: (context, child) {
      final phase = scanController.value;
      final settled = searchComplete;
      return Stack(
        alignment: Alignment.center,
        children: [
          child!,
          for (var ring = 0; ring < 3; ring++)
            _expandingWave((phase + ring / 3) % 1),
          Transform.rotate(
            angle: phase * math.pi * 2,
            child: SizedBox(
              width: 218,
              height: 218,
              child: Align(
                alignment: Alignment.topCenter,
                child: Container(
                  width: 9,
                  height: 9,
                  decoration: BoxDecoration(
                    color: const Color(0xFF0D9488).withValues(alpha: 0.78),
                    shape: BoxShape.circle,
                    boxShadow: const [
                      BoxShadow(color: Color(0x5579D8C4), blurRadius: 10),
                    ],
                  ),
                ),
              ),
            ),
          ),
          AnimatedScale(
            scale: settled
                ? 1.12
                : 0.88 + (math.sin(phase * math.pi * 2) + 1) * 0.06,
            duration: const Duration(milliseconds: 360),
            curve: Curves.easeOutCubic,
            child: AnimatedContainer(
              duration: const Duration(milliseconds: 360),
              width: 26,
              height: 26,
              decoration: BoxDecoration(
                color: settled
                    ? const Color(0xFF0D9488)
                    : const Color(0xFFE8F8F3),
                shape: BoxShape.circle,
                border: Border.all(color: Colors.white, width: 4),
                boxShadow: const [
                  BoxShadow(color: Color(0x3B0D9488), blurRadius: 18),
                ],
              ),
              child: settled
                  ? const Icon(
                      Icons.check_rounded,
                      color: Colors.white,
                      size: 16,
                    )
                  : null,
            ),
          ),
        ],
      );
    },
    child: SvgPicture.asset(
      'assets/images/device_setup/step_1_searching.svg',
      fit: BoxFit.contain,
      height: double.infinity,
      width: double.infinity,
    ),
  );

  Widget _expandingWave(double phase) {
    final easedPhase = Curves.easeOutCubic.transform(phase);
    return IgnorePointer(
      child: Opacity(
        opacity: (1 - easedPhase) * 0.32,
        child: Transform.scale(
          scale: 0.48 + easedPhase * 0.66,
          child: Container(
            width: 170,
            height: 170,
            decoration: BoxDecoration(
              shape: BoxShape.circle,
              border: Border.all(
                color: const Color(0xFF0D9488).withValues(alpha: 0.5),
                width: 1.4,
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _searchStatus(bool compact) => Padding(
    padding: EdgeInsets.only(top: compact ? 24 : 30),
    child: Row(
      mainAxisAlignment: MainAxisAlignment.start,
      children: [
        AnimatedBuilder(
          animation: scanController,
          builder: (context, child) => Opacity(
            opacity:
                0.55 +
                (math.sin(scanController.value * math.pi * 2) + 1) * 0.22,
            child: child,
          ),
          child: Container(
            width: 9,
            height: 9,
            decoration: const BoxDecoration(
              color: Color(0xFF0D9488),
              shape: BoxShape.circle,
            ),
          ),
        ),
        const SizedBox(width: 10),
        Expanded(
          child: Text(
            searchComplete
                ? 'Czujnik znaleziony'
                : 'Szukam w Twojej przestrzeni',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: const TextStyle(
              color: Color(0xFF32766E),
              fontSize: 13,
              fontWeight: FontWeight.w600,
              letterSpacing: 0.1,
            ),
          ),
        ),
      ],
    ),
  );

  Widget _deviceCard(bool compact) => Container(
    margin: EdgeInsets.only(top: compact ? 16 : 22),
    padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 16),
    decoration: BoxDecoration(
      color: Colors.white.withValues(alpha: 0.72),
      borderRadius: BorderRadius.circular(22),
      border: Border.all(
        color: const Color(0xFFD9E2F0).withValues(alpha: 0.72),
      ),
    ),
    child: const Column(
      children: [
        Icon(Icons.sensors_rounded, color: Color(0xFF0D9488), size: 28),
        SizedBox(height: 10),
        Text(
          'Czujnik gotowy do konfiguracji',
          textAlign: TextAlign.center,
          style: TextStyle(
            color: Color(0xFF151C25),
            fontWeight: FontWeight.w700,
          ),
        ),
        SizedBox(height: 6),
        Text(
          'Przejdź dalej, aby dopasować ustawienia do swojej przestrzeni.',
          textAlign: TextAlign.center,
          style: TextStyle(
            color: Color(0xFF6D7A78),
            fontSize: 13,
            height: 1.45,
          ),
        ),
      ],
    ),
  );

  Widget _connectedStatus() => Padding(
    padding: const EdgeInsets.only(top: 18),
    child: _statusPill('Konfiguracja przebiega spokojnie'),
  );

  Widget _statusPill(String label) => Container(
    padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
    decoration: BoxDecoration(
      color: const Color(0xFFE7F8F1),
      borderRadius: BorderRadius.circular(24),
    ),
    child: Text(
      '✦  $label',
      textAlign: TextAlign.center,
      style: const TextStyle(
        color: Color(0xFF087A62),
        fontSize: 12,
        fontWeight: FontWeight.w600,
      ),
    ),
  );

  Widget _roomList(bool compact) => Column(
    children: [
      for (var index = 0; index < _rooms.length; index++) ...[
        if (index > 0) SizedBox(height: compact ? 6 : 8),
        _roomTile(_rooms[index], compact),
      ],
    ],
  );

  Widget _roomTile((SetupRoom, String, String, IconData) room, bool compact) {
    final selected = selectedRoom == room.$1;
    return AnimatedContainer(
      duration: const Duration(milliseconds: 260),
      curve: Curves.easeOutCubic,
      constraints: BoxConstraints(minHeight: compact ? 54 : 62),
      decoration: BoxDecoration(
        color: Colors.white.withValues(alpha: selected ? 1 : 0.88),
        borderRadius: BorderRadius.circular(20),
        border: Border.all(
          color: selected
              ? const Color(0xFF0D9488).withValues(alpha: 0.38)
              : const Color(0xFFE5EBF1),
          width: selected ? 1.4 : 1,
        ),
        boxShadow: const [
          BoxShadow(
            color: Color(0x080D3540),
            blurRadius: 14,
            offset: Offset(0, 4),
          ),
        ],
      ),
      child: Material(
        color: Colors.transparent,
        borderRadius: BorderRadius.circular(20),
        child: InkWell(
          borderRadius: BorderRadius.circular(20),
          onTap: () => onRoomSelected(room.$1),
          child: Padding(
            padding: EdgeInsets.symmetric(
              horizontal: compact ? 14 : 18,
              vertical: compact ? 5 : 8,
            ),
            child: Row(
              children: [
                AnimatedContainer(
                  duration: const Duration(milliseconds: 240),
                  width: compact ? 40 : 50,
                  height: compact ? 40 : 50,
                  decoration: BoxDecoration(
                    color: selected
                        ? const Color(0xFFD2F8EC)
                        : const Color(0xFFEEF3F8),
                    borderRadius: BorderRadius.circular(16),
                  ),
                  child: Icon(
                    room.$4,
                    color: selected
                        ? const Color(0xFF0D9488)
                        : const Color(0xFF64747A),
                    size: compact ? 22 : 26,
                  ),
                ),
                SizedBox(width: compact ? 14 : 18),
                Expanded(
                  child: Column(
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        room.$2,
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          color: const Color(0xFF26313C),
                          fontSize: compact ? 14 : 15,
                          fontWeight: FontWeight.w600,
                          height: 1.2,
                        ),
                      ),
                      const SizedBox(height: 4),
                      Text(
                        room.$3,
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          color: selected
                              ? const Color(0xFF16826F)
                              : const Color(0xFF687579),
                          fontSize: compact ? 11 : 12,
                          height: 1.25,
                        ),
                      ),
                    ],
                  ),
                ),
                SizedBox(width: compact ? 10 : 14),
                AnimatedSwitcher(
                  duration: const Duration(milliseconds: 220),
                  transitionBuilder: (child, animation) => ScaleTransition(
                    scale: CurvedAnimation(
                      parent: animation,
                      curve: Curves.easeOutBack,
                    ),
                    child: child,
                  ),
                  child: Icon(
                    selected
                        ? Icons.check_circle_rounded
                        : Icons.circle_outlined,
                    key: ValueKey(selected),
                    color: selected
                        ? const Color(0xFF0D7F76)
                        : const Color(0xFFD6E0E7),
                    size: compact ? 22 : 25,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _summaryStatus() {
    if (selectedRoom == null) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.only(top: 24),
      child: Align(
        alignment: Alignment.centerLeft,
        child: Container(
          constraints: const BoxConstraints(maxWidth: 360),
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 13),
          decoration: BoxDecoration(
            color: Colors.white.withValues(alpha: 0.72),
            borderRadius: BorderRadius.circular(18),
            border: Border.all(color: const Color(0xFFD7EBE6)),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Container(
                width: 34,
                height: 34,
                decoration: const BoxDecoration(
                  color: Color(0xFFE5F6F0),
                  shape: BoxShape.circle,
                ),
                child: const Icon(
                  Icons.place_rounded,
                  color: Color(0xFF0D9488),
                  size: 19,
                ),
              ),
              const SizedBox(width: 12),
              Flexible(
                child: Text(
                  _roomName(selectedRoom!),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                    color: Color(0xFF26313C),
                    fontSize: 15,
                    fontWeight: FontWeight.w600,
                    letterSpacing: -0.1,
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  String _roomName(SetupRoom room) => switch (room) {
    SetupRoom.office => 'Biurko / Gabinet',
    SetupRoom.bedroom => 'Sypialnia',
    SetupRoom.livingRoom => 'Pokój dzienny',
    SetupRoom.kidsRoom => 'Pokój dziecka',
  };

  Widget _primaryButton(bool compact) => SizedBox(
    height: compact ? 58 : 68,
    width: double.infinity,
    child: ElevatedButton(
      onPressed: canAdvance ? onPrimaryAction : null,
      style: ElevatedButton.styleFrom(
        backgroundColor: const Color(0xFF0D9488),
        foregroundColor: Colors.white,
        elevation: 0,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(18)),
      ),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.center,
        mainAxisSize: MainAxisSize.max,
        children: [
          Flexible(
            child: Text(
              _primaryLabel(),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              textAlign: TextAlign.center,
              style: TextStyle(
                fontSize: compact ? 16 : 20,
                fontWeight: FontWeight.w600,
              ),
            ),
          ),
          const SizedBox(width: 8),
          Icon(Icons.arrow_forward_rounded, size: compact ? 20 : 22),
        ],
      ),
    ),
  );

  String _primaryLabel() => switch (step) {
    DeviceSetupStep.searching => 'Dalej',
    DeviceSetupStep.confirmDevice => 'Kontynuuj',
    DeviceSetupStep.connected => 'Wybierz pokój',
    DeviceSetupStep.selectRoom => 'Dalej',
    DeviceSetupStep.summary => 'Rozpocznij',
  };

  Widget _textButton(String label, VoidCallback callback) => TextButton(
    onPressed: callback,
    style: TextButton.styleFrom(
      foregroundColor: const Color(0xFF6D7A78),
      minimumSize: const Size.fromHeight(44),
    ),
    child: Text(label, textAlign: TextAlign.center),
  );
}
