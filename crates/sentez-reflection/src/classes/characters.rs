//! Characters, tools and animation.

use crate::schema::{d, ClassDef};

pub(super) static CLASSES: &[ClassDef] = &[
    class!(Accoutrement: Instance [] {
        prop AttachmentForward: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop AttachmentPoint: DataType CFrame in "Transform" [] (None None) [save load];
        prop AttachmentPos: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop AttachmentRight: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop AttachmentUp: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
    }),
    class!(Animation: Instance [] {
        prop AnimationContent: DataType Content in "Data" [] (None None) [save load];
        prop AnimationId: DataType ContentId in "Data" [] (None None) [save load];
    }),
    class!(AnimationClip: Instance [NotCreatable] {
        prop Length: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop Loop: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop Priority: Enum AnimationPriority in "Data" [] (None None) [save load] = d::item("AnimationPriority", 2);
    }),
    class!(AnimationController: Instance [] {
        fn GetPlayingAnimationTracks() -> Group Array [Deprecated] (None);
        fn LoadAnimation(animation: Class Animation) -> Class AnimationTrack [Deprecated] (None);
        event AnimationPlayed(animationTrack: Class AnimationTrack) [Deprecated] (None);
    }),
    class!(AnimationTrack: Instance [NotCreatable] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        prop Animation: Class Animation in "Data" [ReadOnly NotReplicated] (None None) [];
        prop IsPlaying: Primitive bool in "Data" [ReadOnly NotReplicated] (None None) [];
        prop Length: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
        prop Looped: Primitive bool in "Data" [] (None None) [];
        prop Priority: Enum AnimationPriority in "Data" [] (None None) [save load];
        prop Speed: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
        prop TimePosition: Primitive float in "Data" [NotReplicated] (None None) [load];
        prop WeightCurrent: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
        prop WeightTarget: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
        fn AdjustSpeed(speed: Primitive float = "1") -> Primitive null [CustomLuaState] (None);
        fn AdjustWeight(weight: Primitive float = "1", fadeTime: Primitive float = "0.100000001") -> Primitive null [CustomLuaState] (None);
        fn GetMarkerReachedSignal(name: Primitive string) -> DataType RBXScriptSignal [] (None);
        fn GetParameter(key: Primitive string) -> Group Variant [] (None);
        fn GetParameterDefaults() -> Group Dictionary [] (None);
        fn GetTargetInstance(name: Primitive string) -> Class Instance [] (None);
        fn GetTargetNames() -> Group Array [] (None);
        fn GetTimeOfKeyframe(keyframeName: Primitive string) -> Primitive double [] (None);
        fn Play(fadeTime: Primitive float = "0.100000001", weight: Primitive float = "1", speed: Primitive float = "1") -> Primitive null [CustomLuaState] (None);
        fn SetParameter(key: Primitive string, value: Group Variant) -> Primitive null [] (None);
        fn SetTargetInstance(name: Primitive string, target: Class Instance) -> Primitive null [] (None);
        fn Stop(fadeTime: Primitive float = "0.100000001") -> Primitive null [CustomLuaState] (None);
        event DidLoop() [] (None);
        event Ended() [] (None);
        event KeyframeReached(keyframeName: Primitive string) [] (None);
        event Stopped() [] (None);
    }),
    class!(Animator: Instance [] {
        prop EvaluationThrottled: Primitive bool in "Behavior" [ReadOnly NotReplicated] (None None) [];
        prop PreferLodEnabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop RootMotion: DataType CFrame in "Behavior" [ReadOnly NotReplicated NotBrowsable] (None None) [];
        prop RootMotionWeight: Primitive float in "Behavior" [ReadOnly NotReplicated NotBrowsable] (None None) [];
        fn ApplyJointVelocities(motors: Group Variant) -> Primitive null [] (None);
        fn GetPlayingAnimationTracks() -> Group Array [] (None);
        fn GetTrackByAnimationId(animationId: DataType ContentId) -> Class AnimationTrack [] (None);
        fn LoadAnimation(animation: Class Animation) -> Class AnimationTrack [] (None);
        fn RegisterEvaluationParallelCallback(callback: DataType Function) -> Primitive null [] (None);
        fn StepAnimations(deltaTime: Primitive float) -> Primitive null [] (None);
        event AnimationPlayed(animationTrack: Class AnimationTrack) [] (None);
    }),
    class!(CharacterAppearance: Instance [NotCreatable] {
    }),
    class!(FaceControls: Instance [] {
        prop ChinRaiser: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop ChinRaiserUpperLip: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop Corrugator: Primitive float in "Brows" [NotReplicated] (None None) [];
        prop EyesLookDown: Primitive float in "Eyes" [NotReplicated] (None None) [];
        prop EyesLookLeft: Primitive float in "Eyes" [NotReplicated] (None None) [];
        prop EyesLookRight: Primitive float in "Eyes" [NotReplicated] (None None) [];
        prop EyesLookUp: Primitive float in "Eyes" [NotReplicated] (None None) [];
        prop FlatPucker: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop Funneler: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop JawDrop: Primitive float in "Jaw" [NotReplicated] (None None) [];
        prop JawLeft: Primitive float in "Jaw" [NotReplicated] (None None) [];
        prop JawRight: Primitive float in "Jaw" [NotReplicated] (None None) [];
        prop LeftBrowLowerer: Primitive float in "Brows" [NotReplicated] (None None) [];
        prop LeftCheekPuff: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop LeftCheekRaiser: Primitive float in "Eyes" [NotReplicated] (None None) [];
        prop LeftDimpler: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop LeftEyeClosed: Primitive float in "Eyes" [NotReplicated] (None None) [];
        prop LeftEyeUpperLidRaiser: Primitive float in "Eyes" [NotReplicated] (None None) [];
        prop LeftInnerBrowRaiser: Primitive float in "Brows" [NotReplicated] (None None) [];
        prop LeftLipCornerDown: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop LeftLipCornerPuller: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop LeftLipStretcher: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop LeftLowerLipDepressor: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop LeftNoseWrinkler: Primitive float in "Brows" [NotReplicated] (None None) [];
        prop LeftOuterBrowRaiser: Primitive float in "Brows" [NotReplicated] (None None) [];
        prop LeftUpperLipRaiser: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop LipPresser: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop LipsTogether: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop LowerLipSuck: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop MouthLeft: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop MouthRight: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop Pucker: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop RightBrowLowerer: Primitive float in "Brows" [NotReplicated] (None None) [];
        prop RightCheekPuff: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop RightCheekRaiser: Primitive float in "Eyes" [NotReplicated] (None None) [];
        prop RightDimpler: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop RightEyeClosed: Primitive float in "Eyes" [NotReplicated] (None None) [];
        prop RightEyeUpperLidRaiser: Primitive float in "Eyes" [NotReplicated] (None None) [];
        prop RightInnerBrowRaiser: Primitive float in "Brows" [NotReplicated] (None None) [];
        prop RightLipCornerDown: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop RightLipCornerPuller: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop RightLipStretcher: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop RightLowerLipDepressor: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop RightNoseWrinkler: Primitive float in "Brows" [NotReplicated] (None None) [];
        prop RightOuterBrowRaiser: Primitive float in "Brows" [NotReplicated] (None None) [];
        prop RightUpperLipRaiser: Primitive float in "Mouth" [NotReplicated] (None None) [];
        prop TongueDown: Primitive float in "Tongue" [NotReplicated] (None None) [];
        prop TongueOut: Primitive float in "Tongue" [NotReplicated] (None None) [];
        prop TongueUp: Primitive float in "Tongue" [NotReplicated] (None None) [];
        prop UpperLipSuck: Primitive float in "Mouth" [NotReplicated] (None None) [];
    }),
    class!(Humanoid: Instance [] {
        prop AutoJumpEnabled: Primitive bool in "Jump Settings" [] (None None) [save load] = d::boolean(true);
        prop AutoRotate: Primitive bool in "Control" [] (None None) [save load] = d::boolean(true);
        prop AutomaticScalingEnabled: Primitive bool in "Game" [] (None None) [save load] = d::boolean(true);
        prop BreakJointsOnDeath: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop CameraOffset: DataType Vector3 in "Data" [] (None None) [];
        prop CollisionType: Enum HumanoidCollisionType in "Behavior" [Deprecated] (None PluginSecurity) [save load];
        prop DisplayDistanceType: Enum HumanoidDisplayDistanceType in "Data" [] (None None) [save load];
        prop DisplayName: Primitive string in "Data" [] (None None) [save load];
        prop EvaluateStateMachine: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop FloorMaterial: Enum Material in "Control" [ReadOnly NotReplicated] (None None) [];
        prop Health: Primitive float in "Game" [NotReplicated] (None None) [load] = d::float(100.0);
        prop HealthDisplayDistance: Primitive float in "Data" [] (None None) [save load] = d::float(100.0);
        prop HealthDisplayType: Enum HumanoidHealthDisplayType in "Data" [] (None None) [save load];
        prop HipHeight: Primitive float in "Game" [] (None None) [save load] = d::float(2.0);
        prop Jump: Primitive bool in "Control" [NotReplicated] (None None) [load];
        prop JumpHeight: Primitive float in "Jump Settings" [] (None None) [save load] = d::float(7.2);
        prop JumpPower: Primitive float in "Jump Settings" [] (None None) [save load] = d::float(50.0);
        prop LeftLeg: Class BasePart in "Data" [Hidden NotReplicated Deprecated] (None None) [load];
        prop MaxHealth: Primitive float in "Game" [] (None None) [save load] = d::float(100.0);
        prop MaxSlopeAngle: Primitive float in "Game" [] (None None) [save load] = d::float(89.0);
        prop MoveDirection: DataType Vector3 in "Control" [ReadOnly NotReplicated] (None None) [];
        prop NameDisplayDistance: Primitive float in "Data" [] (None None) [save load] = d::float(100.0);
        prop NameOcclusion: Enum NameOcclusion in "Data" [] (None None) [save load] = d::item("NameOcclusion", 2);
        prop PlatformStand: Primitive bool in "Control" [] (None None) [];
        prop RequiresNeck: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop RigType: Enum HumanoidRigType in "Data" [] (None None) [save load];
        prop RightLeg: Class BasePart in "Data" [Hidden NotReplicated Deprecated] (None None) [load];
        prop RootPart: Class BasePart in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop SeatPart: Class BasePart in "Control" [ReadOnly NotReplicated] (None None) [];
        prop Sit: Primitive bool in "Control" [] (None None) [];
        prop TargetPoint: DataType Vector3 in "Control" [] (None None) [];
        prop Torso: Class BasePart in "Data" [Hidden NotReplicated Deprecated] (None None) [load];
        prop UseJumpPower: Primitive bool in "Jump Settings" [] (None None) [save load] = d::boolean(true);
        prop UsesAvatarCollider: Primitive bool in "Data" [Hidden] (None NotAccessibleSecurity) [];
        prop WalkSpeed: Primitive float in "Game" [] (None None) [save load] = d::float(16.0);
        prop WalkToPart: Class BasePart in "Control" [] (None None) [];
        prop WalkToPoint: DataType Vector3 in "Control" [] (None None) [];
        prop maxHealth: Primitive float in "Game" [NotReplicated Deprecated] (None None) [load];
        fn AddAccessory(accessory: Class Instance) -> Primitive null [] (None);
        fn AddCustomStatus(status: Primitive string) -> Primitive bool [Deprecated] (None);
        fn AddStatus(status: Enum Status = "Poison") -> Primitive bool [Deprecated] (None);
        fn BuildRigFromAttachments() -> Primitive null [] (None);
        fn ChangeState(state: Enum HumanoidStateType = "None") -> Primitive null [] (None);
        fn EquipTool(tool: Class Instance) -> Primitive null [] (None);
        fn GetAccessories() -> Group Array [] (None);
        fn GetAppliedDescription() -> Class HumanoidDescription [] (None);
        fn GetBodyPartR15(part: Class Instance) -> Enum BodyPartR15 [] (None);
        fn GetCanCollideOnDeath(part: Class BasePart, fallback: Primitive bool) -> Primitive bool [] (None);
        fn GetLimb(part: Class Instance) -> Enum Limb [] (None);
        fn GetMoveVelocity() -> DataType Vector3 [] (None);
        fn GetPlayingAnimationTracks() -> Group Array [Deprecated] (None);
        fn GetRelativeVelocityAtFloor() -> DataType Vector3 [] (None);
        fn GetState() -> Enum HumanoidStateType [] (None);
        fn GetStateEnabled(state: Enum HumanoidStateType) -> Primitive bool [] (None);
        fn GetStatuses() -> Group Array [Deprecated] (None);
        fn HasCustomStatus(status: Primitive string) -> Primitive bool [Deprecated] (None);
        fn HasStatus(status: Enum Status = "Poison") -> Primitive bool [Deprecated] (None);
        fn LoadAnimation(animation: Class Animation) -> Class AnimationTrack [Deprecated] (None);
        fn Move(moveDirection: DataType Vector3, relativeToCamera: Primitive bool = "false") -> Primitive null [] (None);
        fn MoveTo(location: DataType Vector3, part: Class Instance = "nil") -> Primitive null [] (None);
        fn RemoveAccessories() -> Primitive null [] (None);
        fn RemoveCustomStatus(status: Primitive string) -> Primitive bool [Deprecated] (None);
        fn RemoveStatus(status: Enum Status = "Poison") -> Primitive bool [Deprecated] (None);
        fn ReplaceBodyPartR15(bodyPart: Enum BodyPartR15, part: Class BasePart) -> Primitive bool [] (None);
        fn SetStateEnabled(state: Enum HumanoidStateType, enabled: Primitive bool) -> Primitive null [] (None);
        fn TakeDamage(amount: Primitive float) -> Primitive null [] (None);
        fn UnequipTools() -> Primitive null [] (None);
        fn loadAnimation(animation: Class Animation) -> Class AnimationTrack [Deprecated] (None);
        fn takeDamage(amount: Primitive float) -> Primitive null [Deprecated] (None);
        fn ApplyAvatarRulesAsync(avatarRules: Group Variant) -> Primitive null [Yields] (None);
        fn ApplyDescription(humanoidDescription: Class HumanoidDescription, assetTypeVerification: Enum AssetTypeVerification = "Default") -> Primitive null [Yields Deprecated] (None);
        fn ApplyDescriptionAsync(humanoidDescription: Class HumanoidDescription, assetTypeVerification: Enum AssetTypeVerification = "Default") -> Primitive null [Yields] (None);
        fn ApplyDescriptionReset(humanoidDescription: Class HumanoidDescription, assetTypeVerification: Enum AssetTypeVerification = "Default") -> Primitive null [Yields Deprecated] (None);
        fn ApplyDescriptionResetAsync(humanoidDescription: Class HumanoidDescription, assetTypeVerification: Enum AssetTypeVerification = "Default") -> Primitive null [Yields] (None);
        fn PlayEmote(emoteName: Primitive string) -> Primitive bool [Yields Deprecated] (None);
        fn PlayEmoteAsync(emoteName: Primitive string) -> Primitive bool [Yields] (None);
        event AnimationPlayed(animationTrack: Class AnimationTrack) [Deprecated] (None);
        event ApplyDescriptionFinished(description: Class HumanoidDescription) [] (None);
        event Climbing(speed: Primitive float) [] (None);
        event CustomStatusAdded(status: Primitive string) [Deprecated] (None);
        event CustomStatusRemoved(status: Primitive string) [Deprecated] (None);
        event Died() [] (None);
        event FallingDown(active: Primitive bool) [] (None);
        event FreeFalling(active: Primitive bool) [] (None);
        event GettingUp(active: Primitive bool) [] (None);
        event HealthChanged(health: Primitive float) [] (None);
        event Jumping(active: Primitive bool) [] (None);
        event MoveToFinished(reached: Primitive bool) [] (None);
        event PlatformStanding(active: Primitive bool) [] (None);
        event Ragdoll(active: Primitive bool) [] (None);
        event Running(speed: Primitive float) [] (None);
        event Seated(active: Primitive bool, currentSeatPart: Class BasePart) [] (None);
        event StateChanged(old: Enum HumanoidStateType, new: Enum HumanoidStateType) [] (None);
        event StateEnabledChanged(state: Enum HumanoidStateType, isEnabled: Primitive bool) [] (None);
        event StatusAdded(status: Enum Status) [Deprecated] (None);
        event StatusRemoved(status: Enum Status) [Deprecated] (None);
        event Strafing(active: Primitive bool) [] (None);
        event Swimming(speed: Primitive float) [] (None);
        event Touched(touchingPart: Class BasePart, humanoidPart: Class BasePart) [] (None);
    }),
    class!(HumanoidDescription: Instance [] {
        prop AccessoryBlob: Primitive string in "Accessories" [NotReplicated NotScriptable] (None None) [load];
        prop BackAccessory: Primitive string in "Accessories" [NotReplicated] (None None) [load];
        prop BodyTypeScale: Primitive float in "Scale" [] (None None) [save load] = d::float(0.3);
        prop ClimbAnimation: Primitive int64 in "Animation" [] (None None) [save load];
        prop DepthScale: Primitive float in "Scale" [] (None None) [save load] = d::float(1.0);
        prop Face: Primitive int64 in "Body Parts" [] (None None) [save load];
        prop FaceAccessory: Primitive string in "Accessories" [NotReplicated] (None None) [load];
        prop FallAnimation: Primitive int64 in "Animation" [] (None None) [save load];
        prop FrontAccessory: Primitive string in "Accessories" [NotReplicated] (None None) [load];
        prop GraphicTShirt: Primitive int64 in "Clothes" [] (None None) [save load];
        prop HairAccessory: Primitive string in "Accessories" [NotReplicated] (None None) [load];
        prop HatAccessory: Primitive string in "Accessories" [NotReplicated] (None None) [load];
        prop Head: Primitive int64 in "Body Parts" [NotReplicated] (None None) [load];
        prop HeadColor: DataType Color3 in "Body Colors" [NotReplicated] (None None) [load];
        prop HeadScale: Primitive float in "Scale" [] (None None) [save load] = d::float(1.0);
        prop HeightScale: Primitive float in "Scale" [] (None None) [save load] = d::float(1.0);
        prop IdleAnimation: Primitive int64 in "Animation" [] (None None) [save load];
        prop JumpAnimation: Primitive int64 in "Animation" [] (None None) [save load];
        prop LeftArm: Primitive int64 in "Body Parts" [NotReplicated] (None None) [load];
        prop LeftArmColor: DataType Color3 in "Body Colors" [NotReplicated] (None None) [load];
        prop LeftLeg: Primitive int64 in "Body Parts" [NotReplicated] (None None) [load];
        prop LeftLegColor: DataType Color3 in "Body Colors" [NotReplicated] (None None) [load];
        prop MoodAnimation: Primitive int64 in "Animation" [] (None None) [save load];
        prop NeckAccessory: Primitive string in "Accessories" [NotReplicated] (None None) [load];
        prop Pants: Primitive int64 in "Clothes" [] (None None) [save load];
        prop ProportionScale: Primitive float in "Scale" [] (None None) [save load] = d::float(1.0);
        prop RightArm: Primitive int64 in "Body Parts" [NotReplicated] (None None) [load];
        prop RightArmColor: DataType Color3 in "Body Colors" [NotReplicated] (None None) [load];
        prop RightLeg: Primitive int64 in "Body Parts" [NotReplicated] (None None) [load];
        prop RightLegColor: DataType Color3 in "Body Colors" [NotReplicated] (None None) [load];
        prop RunAnimation: Primitive int64 in "Animation" [] (None None) [save load];
        prop Shirt: Primitive int64 in "Clothes" [] (None None) [save load];
        prop ShouldersAccessory: Primitive string in "Accessories" [NotReplicated] (None None) [load];
        prop StaticFacialAnimation: Primitive bool in "Animation" [] (None None) [save load];
        prop SwimAnimation: Primitive int64 in "Animation" [] (None None) [save load];
        prop Torso: Primitive int64 in "Body Parts" [NotReplicated] (None None) [load];
        prop TorsoColor: DataType Color3 in "Body Colors" [NotReplicated] (None None) [load];
        prop UseAvatarSettings: Primitive bool in "Data" [] (None None) [save load];
        prop WaistAccessory: Primitive string in "Accessories" [NotReplicated] (None None) [load];
        prop WalkAnimation: Primitive int64 in "Animation" [] (None None) [save load];
        prop WidthScale: Primitive float in "Scale" [] (None None) [save load] = d::float(1.0);
        fn AddEmote(name: Primitive string, assetId: Primitive int64) -> Primitive null [] (None);
        fn GetAccessories(includeRigidAccessories: Primitive bool) -> Group Array [] (None);
        fn GetEmotes() -> Group Dictionary [] (None);
        fn GetEquippedEmotes() -> Group Array [] (None);
        fn RemoveEmote(name: Primitive string) -> Primitive null [] (None);
        fn SetAccessories(accessories: Group Array, includeRigidAccessories: Primitive bool) -> Primitive null [] (None);
        fn SetEmotes(emotes: Group Dictionary) -> Primitive null [] (None);
        fn SetEquippedEmotes(equippedEmotes: Group Array) -> Primitive null [] (None);
        event EmotesChanged(newEmotes: Group Dictionary) [] (None);
        event EquippedEmotesChanged(newEquippedEmotes: Group Array) [] (None);
    }),
    class!(Keyframe: Instance [] {
        prop Time: Primitive float in "Data" [] (None None) [save load];
        fn AddMarker(marker: Class Instance) -> Primitive null [] (None);
        fn AddPose(pose: Class Instance) -> Primitive null [] (None);
        fn GetMarkers() -> DataType Instances [] (None);
        fn GetPoses() -> DataType Instances [] (None);
        fn RemoveMarker(marker: Class Instance) -> Primitive null [] (None);
        fn RemovePose(pose: Class Instance) -> Primitive null [] (None);
    }),
    class!(PoseBase: Instance [NotCreatable] {
        prop EasingDirection: Enum PoseEasingDirection in "Data" [] (None None) [save load];
        prop EasingStyle: Enum PoseEasingStyle in "Data" [] (None None) [save load];
        prop Weight: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
    }),
    class!(Accessory: Accoutrement [] {
        prop AccessoryType: Enum AccessoryType in "Data" [] (None None) [save load];
    }),
    class!(BodyColors: CharacterAppearance [] {
        prop HeadColor: DataType BrickColor in "Appearance" [] (None None) [load];
        prop HeadColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.9921569, 0.9176471, 0.5529412);
        prop LeftArmColor: DataType BrickColor in "Appearance" [] (None None) [load];
        prop LeftArmColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.9921569, 0.9176471, 0.5529412);
        prop LeftLegColor: DataType BrickColor in "Appearance" [] (None None) [load];
        prop LeftLegColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.050980397, 0.41176474, 0.6745098);
        prop RightArmColor: DataType BrickColor in "Appearance" [] (None None) [load];
        prop RightArmColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.9921569, 0.9176471, 0.5529412);
        prop RightLegColor: DataType BrickColor in "Appearance" [] (None None) [load];
        prop RightLegColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.050980397, 0.41176474, 0.6745098);
        prop TorsoColor: DataType BrickColor in "Appearance" [] (None None) [load];
        prop TorsoColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.15686275, 0.49803925, 0.2784314);
    }),
    class!(CharacterMesh: CharacterAppearance [] {
        prop BaseTextureContent: DataType Content in "Data" [] (None None) [save load];
        prop BaseTextureId: Primitive int64 in "Data" [] (None None) [save load];
        prop BodyPart: Enum BodyPart in "Data" [] (None None) [save load];
        prop MeshContent: DataType Content in "Data" [] (None None) [save load];
        prop MeshId: Primitive int64 in "Data" [] (None None) [save load];
        prop OverlayTextureContent: DataType Content in "Data" [] (None None) [save load];
        prop OverlayTextureId: Primitive int64 in "Data" [] (None None) [save load];
    }),
    class!(Clothing: CharacterAppearance [NotCreatable] {
        prop Color3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
    }),
    class!(Hat: Accoutrement [Deprecated] {
    }),
    class!(KeyframeSequence: AnimationClip [] {
        prop AuthoredHipHeight: Primitive float in "Data" [Hidden] (PluginSecurity PluginSecurity) [save load] = d::float(2.0);
        fn AddKeyframe(keyframe: Class Instance) -> Primitive null [] (None);
        fn GetKeyframes() -> DataType Instances [] (None);
        fn RemoveKeyframe(keyframe: Class Instance) -> Primitive null [] (None);
    }),
    class!(NumberPose: PoseBase [] {
        prop Value: Primitive double in "Data" [] (None None) [save load];
    }),
    class!(Pose: PoseBase [] {
        prop CFrame: DataType CFrame in "Data" [] (None None) [save load];
        prop MaskWeight: Primitive float in "Data" [NotReplicated Deprecated] (None None) [load];
        fn AddSubPose(pose: Class Instance) -> Primitive null [] (None);
        fn GetSubPoses() -> DataType Instances [] (None);
        fn RemoveSubPose(pose: Class Instance) -> Primitive null [] (None);
    }),
    class!(ShirtGraphic: CharacterAppearance [] {
        prop Color3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop Graphic: DataType ContentId in "Appearance" [] (None None) [save load];
        prop TextureContent: DataType Content in "Appearance" [] (None None) [save load];
    }),
    class!(Skin: CharacterAppearance [Deprecated] {
        prop SkinColor: DataType BrickColor in "Appearance" [] (None None) [save load] = d::int(226);
    }),
    class!(Pants: Clothing [] {
        prop PantsTemplate: DataType ContentId in "Appearance" [] (None None) [save load];
        prop PantsTemplateContent: DataType Content in "Appearance" [] (None None) [save load];
    }),
    class!(Shirt: Clothing [] {
        prop ShirtTemplate: DataType ContentId in "Appearance" [] (None None) [save load];
        prop ShirtTemplateContent: DataType Content in "Appearance" [] (None None) [save load];
    }),
];
