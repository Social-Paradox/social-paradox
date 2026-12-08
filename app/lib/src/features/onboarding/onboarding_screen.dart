import 'package:material_ui/material_ui.dart';

import 'onboarding_step.dart';
import 'onboarding_step_view.dart';

class OnboardingScreen extends StatefulWidget {
  const OnboardingScreen({required this.onFinish, super.key});

  final VoidCallback onFinish;

  @override
  State<OnboardingScreen> createState() => _OnboardingScreenState();
}

class _OnboardingScreenState extends State<OnboardingScreen> {
  static const pageDuration = Duration(milliseconds: 280);

  final PageController _pageController = PageController();
  int _currentIndex = 0;

  static const List<OnboardingStep> _steps = [
    OnboardingStep(
      title: 'Gdy powietrze odbiera jasność myślenia',
      description: 'Duszne powietrze i rosnące CO₂ po cichu osłabiają energię i cierpliwość, zanim zauważysz zmęczenie. Zadbaj o oddech i daj głowie wytchnienie.',
      svgAssetPath: 'assets/images/onboarding/step_1.svg',
      primaryActionLabel: 'Dalej',
    ),
    OnboardingStep(
      title: 'Uwaga bez przeciążenia',
      description: 'Nie musisz pilnować liczb. Podpowiemy wtedy, gdy mała zmiana może naprawdę poprawić Twoje samopoczucie.',
      svgAssetPath: 'assets/images/onboarding/step_2.svg',
      primaryActionLabel: 'Dalej',
    ),
    OnboardingStep(
      title: 'Reset przestrzeni, który daje ulgę',
      description: 'Krótkie, intensywne wietrzenie odświeża powietrze i myśli, bez wychładzania wnętrza i przerywania Twojego rytmu.',
      svgAssetPath: 'assets/images/onboarding/step_3.svg',
      primaryActionLabel: 'Dalej',
    ),
    OnboardingStep(
      title: 'Połącz się z tym, co ważne',
      description: 'Skonfiguruj czujnik przez sieć, aby aplikacja mogła dopasować podpowiedzi do rzeczywistych warunków w Twoim otoczeniu.',
      svgAssetPath: 'assets/images/onboarding/step_4.svg',
      primaryActionLabel: 'Połącz przez sieć',
    ),
  ];

  static const _backgroundGradient = LinearGradient(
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
  void dispose() {
    _pageController.dispose();
    super.dispose();
  }

  void _handlePrimaryAction() {
    if (_currentIndex == _steps.length - 1) {
      widget.onFinish();
      return;
    }

    _pageController.nextPage(
      duration: pageDuration,
      curve: Curves.easeInOutCubic,
    );
  }

  void _handleSystemBack() {
    if (_currentIndex > 0 && _pageController.hasClients) {
      _pageController.previousPage(
        duration: pageDuration,
        curve: Curves.easeInOutCubic,
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    return PopScope<Object?>(
      canPop: _currentIndex == 0,
      onPopInvokedWithResult: (didPop, result) {
        if (!didPop) _handleSystemBack();
      },
      child: Scaffold(
        backgroundColor: Colors.transparent,
        body: DecoratedBox(
          decoration: const BoxDecoration(gradient: _backgroundGradient),
          child: SafeArea(
            child: PageView.builder(
              controller: _pageController,
              physics: const NeverScrollableScrollPhysics(),
              itemCount: _steps.length,
              onPageChanged: (index) => setState(() => _currentIndex = index),
              itemBuilder: (context, index) => OnboardingStepView(
                step: _steps[index],
                onPrimaryAction: _handlePrimaryAction,
              ),
            ),
          ),
        ),
      ),
    );
  }
}
