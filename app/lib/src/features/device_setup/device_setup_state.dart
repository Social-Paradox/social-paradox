enum DeviceSetupStep {
  searching,
  confirmDevice,
  connected,
  selectRoom,
  summary,
}

enum SetupRoom { office, bedroom, livingRoom, kidsRoom }

class DeviceSetupState {
  const DeviceSetupState({
    this.step = DeviceSetupStep.searching,
    this.selectedRoom,
  });

  final DeviceSetupStep step;
  final SetupRoom? selectedRoom;

  DeviceSetupState copyWith({DeviceSetupStep? step, SetupRoom? selectedRoom}) =>
      DeviceSetupState(
        step: step ?? this.step,
        selectedRoom: selectedRoom ?? this.selectedRoom,
      );
}
