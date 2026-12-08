import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'device_setup_state.dart';
import 'device_setup_step_view.dart';

class DeviceSetupScreen extends StatefulWidget {
  const DeviceSetupScreen({required this.onComplete, super.key});

  final VoidCallback onComplete;

  @override
  State<DeviceSetupScreen> createState() => _DeviceSetupScreenState();
}

class _DeviceSetupScreenState extends State<DeviceSetupScreen>
    with TickerProviderStateMixin {
  static const _transitionDuration = Duration(milliseconds: 380);
  static const _searchDuration = Duration(milliseconds: 2900);

  final PageController _pageController = PageController();
  DeviceSetupState _state = const DeviceSetupState();
  late final AnimationController _breathController;
  late final AnimationController _scanController;
  late final Animation<double> _breathScale;
  late final Animation<double> _breathOpacity;
  Timer? _searchTimer;
  Timer? _confirmationTimer;
  bool _searchComplete = false;

  static const _background = LinearGradient(
    begin: Alignment.topLeft,
    end: Alignment.bottomRight,
    colors: [
      Color(0xFFDDF5F4),
      Color(0xFFF5F7FF),
      Color(0xFFDEFAF2),
      Color(0xFFF9FAFF),
    ],
    stops: [0, 0.42, 0.76, 1],
  );

  @override
  void initState() {
    super.initState();
    _breathController = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 4200),
    )..repeat(reverse: true);
    final breathingCurve = CurvedAnimation(
      parent: _breathController,
      curve: Curves.easeInOutSine,
    );
    _breathScale = Tween<double>(
      begin: 0.985,
      end: 1.015,
    ).animate(breathingCurve);
    _breathOpacity = Tween<double>(begin: 0.82, end: 1).animate(breathingCurve);
    _scanController = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 1900),
    );
    _startSearchSequence();
  }

  @override
  void dispose() {
    _searchTimer?.cancel();
    _confirmationTimer?.cancel();
    _pageController.dispose();
    _breathController.dispose();
    _scanController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return PopScope<Object?>(
      canPop: _state.step == DeviceSetupStep.searching,
      onPopInvokedWithResult: (didPop, result) {
        if (!didPop) _handleSystemBack();
      },
      child: Scaffold(
        backgroundColor: Colors.transparent,
        body: DecoratedBox(
          decoration: const BoxDecoration(gradient: _background),
          child: SafeArea(
            child: PageView.builder(
              controller: _pageController,
              physics: const NeverScrollableScrollPhysics(),
              itemCount: DeviceSetupStep.values.length,
              onPageChanged: _handlePageChanged,
              itemBuilder: (context, index) {
                final step = DeviceSetupStep.values[index];
                return DeviceSetupStepView(
                  step: step,
                  selectedRoom: _state.selectedRoom,
                  breathScale: _breathScale,
                  breathOpacity: _breathOpacity,
                  scanController: _scanController,
                  searchComplete: _searchComplete,
                  canAdvance: _canAdvanceFrom(step),
                  onPrimaryAction: () => _handlePrimaryAction(step),
                  onSearchAgain: () => _goToStep(DeviceSetupStep.searching),
                  onRoomSelected: _selectRoom,
                );
              },
            ),
          ),
        ),
      ),
    );
  }

  bool _canAdvanceFrom(DeviceSetupStep step) =>
      step != DeviceSetupStep.selectRoom || _state.selectedRoom != null;

  void _handlePrimaryAction(DeviceSetupStep step) {
    if (step == DeviceSetupStep.summary) {
      widget.onComplete();
      return;
    }
    if (step == DeviceSetupStep.searching) return;
    _goToStep(DeviceSetupStep.values[step.index + 1]);
  }

  void _selectRoom(SetupRoom room) {
    setState(() => _state = _state.copyWith(selectedRoom: room));
  }

  void _handleSystemBack() {
    if (_state.step.index == 0 || !_pageController.hasClients) return;
    _goToStep(DeviceSetupStep.values[_state.step.index - 1]);
  }

  void _handlePageChanged(int index) {
    final previousIndex = _state.step.index;
    if (index > previousIndex &&
        _state.step == DeviceSetupStep.selectRoom &&
        _state.selectedRoom == null) {
      _pageController.animateToPage(
        previousIndex,
        duration: _transitionDuration,
        curve: Curves.easeOutCubic,
      );
      return;
    }

    setState(() {
      _state = _state.copyWith(step: DeviceSetupStep.values[index]);
      _searchComplete = false;
    });

    _searchTimer?.cancel();
    _confirmationTimer?.cancel();
    if (index == DeviceSetupStep.searching.index) {
      _startSearchSequence();
    } else {
      _scanController.stop();
      _scanController.reset();
    }
  }

  void _startSearchSequence() {
    _searchTimer?.cancel();
    _confirmationTimer?.cancel();
    _searchComplete = false;
    _scanController.repeat();
    _searchTimer = Timer(_searchDuration, _confirmSearchResult);
  }

  void _confirmSearchResult() {
    if (!mounted || _state.step != DeviceSetupStep.searching) return;
    setState(() => _searchComplete = true);
    _scanController.stop();
    _scanController.animateTo(
      1,
      duration: const Duration(milliseconds: 420),
      curve: Curves.easeOutCubic,
    );
    _confirmationTimer = Timer(const Duration(milliseconds: 480), () {
      if (mounted && _state.step == DeviceSetupStep.searching) {
        _goToStep(DeviceSetupStep.confirmDevice);
      }
    });
  }

  void _goToStep(DeviceSetupStep step) {
    if (!_pageController.hasClients || step == _state.step) return;
    _pageController.animateToPage(
      step.index,
      duration: _transitionDuration,
      curve: Curves.easeOutCubic,
    );
  }
}
