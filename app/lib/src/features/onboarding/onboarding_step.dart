class OnboardingStep {
  const OnboardingStep({
    required this.title,
    required this.description,
    required this.svgAssetPath,
    required this.primaryActionLabel,
  });

  final String title;
  final String description;
  final String svgAssetPath;
  final String primaryActionLabel;
}
