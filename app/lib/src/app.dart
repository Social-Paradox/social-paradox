import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:social_paradox/src/features/device_setup/device_setup_screen.dart';

import 'features/onboarding/onboarding_screen.dart';

class App extends StatefulWidget {
  const App({super.key});

  @override
  State<App> createState() => _AppState();
}

class _AppState extends State<App> {
  bool _setupStarted = false;
  bool _setupComplete = false;

  void _startSetup() => setState(() => _setupStarted = true);

  void _finishSetup() => setState(() => _setupComplete = true);

  @override
  Widget build(BuildContext context) {
    return AnnotatedRegion<SystemUiOverlayStyle>(
      value: const SystemUiOverlayStyle(
        systemNavigationBarColor: Colors.transparent,
        systemNavigationBarDividerColor: Colors.transparent,
        systemNavigationBarIconBrightness: Brightness.dark,
      ),
      child: MaterialApp(
        debugShowCheckedModeBanner: false,
        theme: ThemeData(
          useMaterial3: true,
          fontFamily: 'Inter',
          colorScheme: ColorScheme.fromSeed(seedColor: const Color(0xFF0D9488)),
        ),
        home: _setupComplete
            ? null
            : _setupStarted
            ? DeviceSetupScreen(onComplete: _finishSetup)
            : OnboardingScreen(onFinish: _startSetup),
      ),
    );
  }
}
