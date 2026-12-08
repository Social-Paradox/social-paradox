import 'package:flutter_svg/flutter_svg.dart';
import 'package:material_ui/material_ui.dart';

import 'onboarding_step.dart';

class OnboardingStepView extends StatelessWidget {
  const OnboardingStepView({
    required this.step,
    required this.onPrimaryAction,
    super.key,
  });

  final OnboardingStep step;
  final VoidCallback onPrimaryAction;

  static const _buttonColor = Color(0xFF0D9488);
  static const _titleColor = Color(0xFF151C25);
  static const _bodyColor = Color(0xFF3D4948);

  @override
  Widget build(BuildContext context) {
    final mediaSize = MediaQuery.sizeOf(context);
    final compact = mediaSize.height < 720;
    final horizontalPadding = mediaSize.width < 380 ? 24.0 : 32.0;
    final stepNumber =
        int.tryParse(step.svgAssetPath.split('step_').last.split('.').first) ??
        1;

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
            final artworkHeight = (constraints.maxHeight * 0.37).clamp(
              160.0,
              300.0,
            );

            return Center(
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 520),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    _rhythmHeader(stepNumber),
                    SizedBox(height: compact ? 12 : 20),
                    Expanded(
                      child: SingleChildScrollView(
                        physics: const BouncingScrollPhysics(),
                        padding: const EdgeInsets.only(bottom: 20),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            SizedBox(
                              height: artworkHeight,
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
                                              begin: const Offset(0, 0.025),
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
                                child: Center(
                                  key: ValueKey(step.svgAssetPath),
                                  child: SvgPicture.asset(
                                    step.svgAssetPath,
                                    fit: BoxFit.contain,
                                  ),
                                ),
                              ),
                            ),
                            SizedBox(height: compact ? 14 : 22),
                            Text(
                              step.title,
                              textAlign: TextAlign.left,
                              style: TextStyle(
                                fontSize: compact ? 23 : 27,
                                fontWeight: FontWeight.w700,
                                height: 1.25,
                                letterSpacing: -0.45,
                                color: _titleColor,
                              ),
                            ),
                            SizedBox(height: compact ? 12 : 18),
                            Text(
                              step.description,
                              textAlign: TextAlign.left,
                              style: TextStyle(
                                fontSize: compact ? 15 : 18,
                                fontWeight: FontWeight.w400,
                                height: 1.52,
                                color: _bodyColor,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                    SizedBox(
                      height: compact ? 58 : 68,
                      width: double.infinity,
                      child: ElevatedButton(
                        onPressed: onPrimaryAction,
                        style: ElevatedButton.styleFrom(
                          backgroundColor: _buttonColor,
                          foregroundColor: Colors.white,
                          elevation: 0,
                          shape: RoundedRectangleBorder(
                            borderRadius: BorderRadius.circular(18),
                          ),
                        ),
                        child: Row(
                          mainAxisAlignment: MainAxisAlignment.center,
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Flexible(
                              child: Text(
                                step.primaryActionLabel,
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
                            Icon(
                              Icons.arrow_forward_rounded,
                              size: compact ? 20 : 22,
                            ),
                          ],
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            );
          },
        ),
      ),
    );
  }

  Widget _rhythmHeader(int stepNumber) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 4),
    child: Row(
      children: [
        Container(
          width: 34,
          height: 34,
          decoration: BoxDecoration(
            color: Colors.white.withValues(alpha: 0.76),
            shape: BoxShape.circle,
            border: Border.all(color: const Color(0xFFD1EDE6)),
          ),
          alignment: Alignment.center,
          child: Text(
            stepNumber.toString().padLeft(2, '0'),
            style: const TextStyle(
              color: Color(0xFF0D8075),
              fontSize: 11,
              fontWeight: FontWeight.w700,
              letterSpacing: 0.4,
            ),
          ),
        ),
        const SizedBox(width: 12),
        Expanded(
          child: Text(
            'MAŁE ZMIANY, WIĘCEJ LEKKOŚCI',
            style: TextStyle(
              color: const Color(0xFF4D7772).withValues(alpha: 0.88),
              fontSize: 10,
              fontWeight: FontWeight.w700,
              letterSpacing: 1.05,
            ),
          ),
        ),
        const SizedBox(width: 12),
        Row(
          children: List<Widget>.generate(4, (index) {
            final active = index + 1 == stepNumber;
            return AnimatedContainer(
              duration: const Duration(milliseconds: 260),
              curve: Curves.easeOutCubic,
              width: active ? 19 : 5,
              height: 5,
              margin: const EdgeInsets.only(left: 4),
              decoration: BoxDecoration(
                color: active
                    ? const Color(0xFF0D9488)
                    : const Color(0xFF9DCFC4),
                borderRadius: BorderRadius.circular(8),
              ),
            );
          }),
        ),
      ],
    ),
  );
}
