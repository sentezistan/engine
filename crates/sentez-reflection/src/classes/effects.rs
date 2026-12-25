//! Lighting, sound, particles and surface effects.

use crate::schema::{d, ClassDef};

pub(super) static CLASSES: &[ClassDef] = &[
    class!(Atmosphere: Instance [] {
        prop Color: DataType Color3 in "State" [] (None None) [save load] = d::color(0.7843, 0.6667, 0.4235);
        prop Decay: DataType Color3 in "State" [] (None None) [save load] = d::color(0.3608, 0.2353, 0.0549);
        prop Density: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.395);
        prop Glare: Primitive float in "State" [] (None None) [save load];
        prop Haze: Primitive float in "State" [] (None None) [save load];
        prop Offset: Primitive float in "Appearance" [] (None None) [save load];
    }),
    class!(Beam: Instance [] {
        prop Attachment0: Class Attachment in "Shape" [] (None None) [save load];
        prop Attachment1: Class Attachment in "Shape" [] (None None) [save load];
        prop Brightness: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop Color: DataType ColorSequence in "Appearance" [] (None None) [save load] = d::color_sequence(&[(0.0, 1.0, 1.0, 1.0), (1.0, 1.0, 1.0, 1.0)]);
        prop CurveSize0: Primitive float in "Shape" [] (None None) [save load];
        prop CurveSize1: Primitive float in "Shape" [] (None None) [save load];
        prop Enabled: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
        prop FaceCamera: Primitive bool in "Shape" [] (None None) [save load];
        prop LightEmission: Primitive float in "Appearance" [] (None None) [save load];
        prop LightInfluence: Primitive float in "Appearance" [] (None None) [save load];
        prop LocalTransparencyModifier: Primitive float in "Appearance" [Hidden NotReplicated] (None None) [];
        prop Segments: Primitive int in "Shape" [] (None None) [save load] = d::int(10);
        prop Texture: DataType ContentId in "Appearance" [] (None None) [save load];
        prop TextureContent: DataType Content in "Appearance" [] (None None) [save load];
        prop TextureLength: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop TextureMode: Enum TextureMode in "Appearance" [] (None None) [save load];
        prop TextureSpeed: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop Transparency: DataType NumberSequence in "Appearance" [] (None None) [save load] = d::number_sequence(&[(0.0, 0.5, 0.0), (1.0, 0.5, 0.0)]);
        prop Width0: Primitive float in "Shape" [] (None None) [save load] = d::float(1.0);
        prop Width1: Primitive float in "Shape" [] (None None) [save load] = d::float(1.0);
        prop ZOffset: Primitive float in "Appearance" [] (None None) [save load];
        fn SetTextureOffset(offset: Primitive float = "0") -> Primitive null [] (None);
    }),
    class!(Clouds: Instance [] {
        prop Color: DataType Color3 in "State" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop Cover: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.5);
        prop Density: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.7);
        prop Enabled: Primitive bool in "State" [] (None None) [save load] = d::boolean(true);
    }),
    class!(Explosion: Instance [] {
        prop BlastPressure: Primitive float in "Data" [] (None None) [save load] = d::float(500000.0);
        prop BlastRadius: Primitive float in "Data" [] (None None) [save load] = d::float(4.0);
        prop DestroyJointRadiusPercent: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
        prop ExplosionType: Enum ExplosionType in "Data" [] (None None) [save load] = d::item("ExplosionType", 1);
        prop LocalTransparencyModifier: Primitive float in "Data" [Hidden NotReplicated] (None None) [];
        prop Position: DataType Vector3 in "Data" [] (None None) [save load];
        prop TimeScale: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
        prop Visible: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        event Hit(part: Class BasePart, distance: Primitive float) [] (None);
    }),
    class!(FaceInstance: Instance [NotCreatable NotBrowsable] {
        prop Face: Enum NormalId in "Data" [] (None None) [save load] = d::item("NormalId", 5);
    }),
    class!(Fire: Instance [] {
        prop Color: DataType Color3 in "Data" [] (None None) [save load] = d::color(0.92549026, 0.54509807, 0.27450982);
        prop Enabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop Heat: Primitive float in "Data" [NotReplicated] (None None) [load] = d::float(9.0);
        prop LocalTransparencyModifier: Primitive float in "Data" [Hidden NotReplicated] (None None) [];
        prop SecondaryColor: DataType Color3 in "Data" [] (None None) [save load] = d::color(0.54509807, 0.3137255, 0.21568629);
        prop Size: Primitive float in "Data" [NotReplicated] (None None) [load] = d::float(5.0);
        prop TimeScale: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
        prop size: Primitive float in "Data" [NotReplicated Deprecated] (None None) [load];
    }),
    class!(ForceField: Instance [] {
        prop Visible: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    }),
    class!(Highlight: Instance [] {
        prop Adornee: Class Instance in "Data" [] (None None) [save load];
        prop DepthMode: Enum HighlightDepthMode in "Data" [] (None None) [save load];
        prop Enabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop FillColor: DataType Color3 in "Data" [] (None None) [save load] = d::color(1.0, 0.0, 0.0);
        prop FillTransparency: Primitive float in "Data" [] (None None) [save load] = d::float(0.5);
        prop OutlineColor: DataType Color3 in "Data" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop OutlineTransparency: Primitive float in "Data" [] (None None) [save load];
    }),
    class!(Light: Instance [NotCreatable] {
        prop Brightness: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop Color: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop Enabled: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
        prop Shadows: Primitive bool in "Appearance" [] (None None) [save load];
    }),
    class!(MaterialVariant: Instance [] {
        prop AlphaMode: Enum AlphaMode in "Appearance" [NotBrowsable] (None None) [save load] = d::item("AlphaMode", 3);
        prop BaseMaterial: Enum Material in "Appearance" [] (None PluginSecurity) [save load] = d::item("Material", 256);
        prop ColorMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop ColorMapContent: DataType Content in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop CustomPhysicalProperties: DataType PhysicalProperties in "Material" [] (None None) [save load];
        prop EmissiveMaskContent: DataType Content in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop EmissiveStrength: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop EmissiveTint: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop MaterialPattern: Enum MaterialPattern in "Appearance" [] (None None) [save load];
        prop MetalnessMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop MetalnessMapContent: DataType Content in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop NormalMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop NormalMapContent: DataType Content in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop RoughnessMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop RoughnessMapContent: DataType Content in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop StudsPerTile: Primitive float in "Appearance" [] (None None) [save load] = d::float(10.0);
    }),
    class!(ParticleEmitter: Instance [] {
        prop Acceleration: DataType Vector3 in "Motion" [] (None None) [save load];
        prop Brightness: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop Color: DataType ColorSequence in "Appearance" [] (None None) [save load] = d::color_sequence(&[(0.0, 1.0, 1.0, 1.0), (1.0, 1.0, 1.0, 1.0)]);
        prop Drag: Primitive float in "Particles" [] (None None) [save load];
        prop EmissionDirection: Enum NormalId in "Emission" [] (None None) [save load] = d::item("NormalId", 1);
        prop Enabled: Primitive bool in "Emission" [] (None None) [save load] = d::boolean(true);
        prop FlipbookBlendFrames: Primitive bool in "Flipbook" [] (None None) [save load] = d::boolean(true);
        prop FlipbookFramerate: DataType NumberRange in "Flipbook" [] (None None) [save load] = d::range(1.0, 1.0);
        prop FlipbookIncompatible: Primitive string in "Flipbook" [] (None None) [save load] = d::string("Particle texture must be 1024 by 1024 to use flipbooks.");
        prop FlipbookLayout: Enum ParticleFlipbookLayout in "Flipbook" [] (None None) [save load];
        prop FlipbookMode: Enum ParticleFlipbookMode in "Flipbook" [] (None None) [save load];
        prop FlipbookSizeX: Primitive int in "Flipbook" [] (None None) [save load] = d::int(1);
        prop FlipbookSizeY: Primitive int in "Flipbook" [] (None None) [save load] = d::int(1);
        prop FlipbookStartRandom: Primitive bool in "Flipbook" [] (None None) [save load];
        prop Lifetime: DataType NumberRange in "Emission" [] (None None) [save load] = d::range(5.0, 10.0);
        prop LightEmission: Primitive float in "Appearance" [] (None None) [save load];
        prop LightInfluence: Primitive float in "Appearance" [] (None None) [save load];
        prop LocalTransparencyModifier: Primitive float in "Appearance" [Hidden NotReplicated] (None None) [];
        prop LockedToPart: Primitive bool in "Particles" [] (None None) [save load];
        prop Orientation: Enum ParticleOrientation in "Appearance" [] (None None) [save load];
        prop Rate: Primitive float in "Emission" [] (None None) [save load] = d::float(20.0);
        prop RotSpeed: DataType NumberRange in "Emission" [] (None None) [save load];
        prop Rotation: DataType NumberRange in "Emission" [] (None None) [save load];
        prop Shape: Enum ParticleEmitterShape in "EmitterShape" [] (None None) [save load];
        prop ShapeInOut: Enum ParticleEmitterShapeInOut in "EmitterShape" [] (None None) [save load];
        prop ShapePartial: Primitive float in "EmitterShape" [] (None None) [save load] = d::float(1.0);
        prop ShapeStyle: Enum ParticleEmitterShapeStyle in "EmitterShape" [] (None None) [save load];
        prop Size: DataType NumberSequence in "Appearance" [] (None None) [save load] = d::number_sequence(&[(0.0, 1.0, 0.0), (1.0, 1.0, 0.0)]);
        prop Speed: DataType NumberRange in "Emission" [] (None None) [save load] = d::range(5.0, 5.0);
        prop SpreadAngle: DataType Vector2 in "Emission" [] (None None) [save load];
        prop Squash: DataType NumberSequence in "Appearance" [] (None None) [save load];
        prop Texture: DataType ContentId in "Appearance" [] (None None) [save load];
        prop TextureContent: DataType Content in "Appearance" [] (None None) [save load];
        prop TimeScale: Primitive float in "Particles" [] (None None) [save load] = d::float(1.0);
        prop Transparency: DataType NumberSequence in "Appearance" [] (None None) [save load];
        prop VelocityInheritance: Primitive float in "Particles" [] (None None) [save load];
        prop VelocitySpread: Primitive float in "Emission" [NotReplicated Deprecated] (None None) [load];
        prop WindAffectsDrag: Primitive bool in "Particles" [] (None None) [save load];
        prop ZOffset: Primitive float in "Appearance" [] (None None) [save load];
        fn Clear() -> Primitive null [] (None);
        fn Emit(particleCount: Primitive int = "16") -> Primitive null [] (None);
    }),
    class!(PostEffect: Instance [NotCreatable] {
        prop Enabled: Primitive bool in "State" [] (None None) [save load] = d::boolean(true);
    }),
    class!(Sky: Instance [] {
        prop CelestialBodiesShown: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
        prop MoonAngularSize: Primitive float in "Appearance" [] (None None) [save load] = d::float(11.0);
        prop MoonTextureContent: DataType Content in "Appearance" [] (None None) [save load];
        prop MoonTextureId: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/moon");
        prop SkyboxBackContent: DataType Content in "Appearance" [] (None None) [save load];
        prop SkyboxBk: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
        prop SkyboxDn: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
        prop SkyboxDownContent: DataType Content in "Appearance" [] (None None) [save load];
        prop SkyboxFrontContent: DataType Content in "Appearance" [] (None None) [save load];
        prop SkyboxFt: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
        prop SkyboxLeftContent: DataType Content in "Appearance" [] (None None) [save load];
        prop SkyboxLf: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
        prop SkyboxOrientation: DataType Vector3 in "Appearance" [] (None None) [save load];
        prop SkyboxRightContent: DataType Content in "Appearance" [] (None None) [save load];
        prop SkyboxRt: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
        prop SkyboxUp: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
        prop SkyboxUpContent: DataType Content in "Appearance" [] (None None) [save load];
        prop StarCount: Primitive int in "Appearance" [] (None None) [save load] = d::int(3000);
        prop SunAngularSize: Primitive float in "Appearance" [] (None None) [save load] = d::float(21.0);
        prop SunTextureContent: DataType Content in "Appearance" [] (None None) [save load];
        prop SunTextureId: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/sun");
    }),
    class!(Smoke: Instance [] {
        prop Color: DataType Color3 in "Data" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop Enabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop LocalTransparencyModifier: Primitive float in "Data" [Hidden NotReplicated] (None None) [];
        prop Opacity: Primitive float in "Data" [NotReplicated] (None None) [load] = d::float(0.5);
        prop RiseVelocity: Primitive float in "Data" [NotReplicated] (None None) [load] = d::float(1.0);
        prop Size: Primitive float in "Data" [NotReplicated] (None None) [load] = d::float(1.0);
        prop TimeScale: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
    }),
    class!(Sound: Instance [] {
        prop AcousticSimulationEnabled: Primitive bool in "Emitter" [] (None None) [save load] = d::boolean(true);
        prop AudioContent: DataType Content in "Asset" [] (None None) [save load];
        prop EmitterSize: Primitive float in "Data" [Deprecated] (None None) [load];
        prop IsLoaded: Primitive bool in "Asset" [ReadOnly NotReplicated] (None None) [];
        prop IsPaused: Primitive bool in "Playback" [Hidden ReadOnly NotReplicated] (None None) [];
        prop IsPlaying: Primitive bool in "Playback" [Hidden ReadOnly NotReplicated] (None None) [];
        prop LoopRegion: DataType NumberRange in "Regions" [] (None None) [save load] = d::range(0.0, 60000.0);
        prop Looped: Primitive bool in "Playback" [] (None None) [save load];
        prop MaxDistance: Primitive float in "Data" [Deprecated] (None None) [];
        prop MinDistance: Primitive float in "Data" [Deprecated] (None None) [load];
        prop Pitch: Primitive float in "Data" [Deprecated] (None None) [load];
        prop PlayOnRemove: Primitive bool in "Behavior" [] (None None) [save load];
        prop PlaybackLoudness: Primitive double in "Playback" [ReadOnly NotReplicated] (None None) [];
        prop PlaybackRegion: DataType NumberRange in "Regions" [] (None None) [save load] = d::range(0.0, 60000.0);
        prop PlaybackRegionsEnabled: Primitive bool in "Playback" [] (None None) [save load];
        prop PlaybackSpeed: Primitive float in "Playback" [NotReplicated] (None None) [save load] = d::float(1.0);
        prop Playing: Primitive bool in "Playback" [NotReplicated] (None None) [save load];
        prop RollOffMaxDistance: Primitive float in "Emitter" [] (None None) [save load] = d::float(10000.0);
        prop RollOffMinDistance: Primitive float in "Emitter" [] (None None) [save load] = d::float(10.0);
        prop RollOffMode: Enum RollOffMode in "Emitter" [] (None None) [save load];
        prop SoundGroup: Class SoundGroup in "Routing" [] (None None) [save load];
        prop SoundId: DataType ContentId in "Asset" [] (None None) [save load];
        prop TimeLength: Primitive double in "Asset" [ReadOnly NotReplicated] (None None) [];
        prop TimePosition: Primitive double in "Playback" [NotReplicated] (None None) [save load];
        prop Volume: Primitive float in "Playback" [] (None None) [save load] = d::float(0.5);
        prop isPlaying: Primitive bool in "Data" [ReadOnly NotReplicated Deprecated] (None None) [];
        fn Pause() -> Primitive null [] (None);
        fn Play() -> Primitive null [] (None);
        fn Resume() -> Primitive null [] (None);
        fn Stop() -> Primitive null [] (None);
        fn pause() -> Primitive null [Deprecated] (None);
        fn play() -> Primitive null [Deprecated] (None);
        fn stop() -> Primitive null [Deprecated] (None);
        event DidLoop(soundId: Primitive string, numOfTimesLooped: Primitive int) [] (None);
        event Ended(soundId: Primitive string) [] (None);
        event Loaded(soundId: Primitive string) [] (None);
        event Paused(soundId: Primitive string) [] (None);
        event Played(soundId: Primitive string) [] (None);
        event Resumed(soundId: Primitive string) [] (None);
        event Stopped(soundId: Primitive string) [] (None);
    }),
    class!(SoundEffect: Instance [NotCreatable] {
        prop Enabled: Primitive bool in "State" [] (None None) [save load] = d::boolean(true);
        prop Priority: Primitive int in "State" [] (None None) [save load];
    }),
    class!(SoundGroup: Instance [] {
        prop Volume: Primitive float in "State" [] (None None) [save load] = d::float(0.5);
    }),
    class!(Sparkles: Instance [] {
        prop Color: DataType Color3 in "Data" [Hidden NotReplicated] (None None) [load];
        prop Enabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop LocalTransparencyModifier: Primitive float in "Data" [Hidden NotReplicated] (None None) [];
        prop SparkleColor: DataType Color3 in "Data" [] (None None) [save load] = d::color(0.5647059, 0.098039225, 1.0);
        prop TimeScale: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
    }),
    class!(SurfaceAppearance: Instance [] {
        prop AlphaMode: Enum AlphaMode in "Appearance" [] (None None) [save load];
        prop Color: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop ColorMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop ColorMapContent: DataType Content in "Appearance" [] (None PluginSecurity) [save load];
        prop EmissiveMaskContent: DataType Content in "Appearance" [] (None PluginSecurity) [save load];
        prop EmissiveStrength: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop EmissiveTint: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop MetalnessMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop MetalnessMapContent: DataType Content in "Appearance" [] (None PluginSecurity) [save load];
        prop NormalMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop NormalMapContent: DataType Content in "Appearance" [] (None PluginSecurity) [save load];
        prop ResampleMode: Enum ResamplerMode in "Appearance" [] (None None) [save load];
        prop RoughnessMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop RoughnessMapContent: DataType Content in "Appearance" [] (None PluginSecurity) [save load];
        prop SurfaceSlot: Primitive int in "Data" [] (None None) [save load];
        prop TexturePack: DataType ContentId in "Appearance" [] (RobloxScriptSecurity RobloxSecurity) [save load];
        prop TexturePackContent: DataType Content in "Appearance" [] (RobloxScriptSecurity RobloxSecurity) [save load];
    }),
    class!(Trail: Instance [] {
        prop Attachment0: Class Attachment in "Data" [] (None None) [save load];
        prop Attachment1: Class Attachment in "Data" [] (None None) [save load];
        prop Brightness: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop Color: DataType ColorSequence in "Appearance" [] (None None) [save load] = d::color_sequence(&[(0.0, 1.0, 1.0, 1.0), (1.0, 1.0, 1.0, 1.0)]);
        prop Enabled: Primitive bool in "Emission" [] (None None) [save load] = d::boolean(true);
        prop FaceCamera: Primitive bool in "Appearance" [] (None None) [save load];
        prop Lifetime: Primitive float in "Emission" [] (None None) [save load] = d::float(2.0);
        prop LightEmission: Primitive float in "Appearance" [] (None None) [save load];
        prop LightInfluence: Primitive float in "Appearance" [] (None None) [save load];
        prop LocalTransparencyModifier: Primitive float in "Appearance" [Hidden NotReplicated] (None None) [];
        prop MaxLength: Primitive float in "Emission" [] (None None) [save load];
        prop MinLength: Primitive float in "Emission" [] (None None) [save load] = d::float(0.1);
        prop Texture: DataType ContentId in "Appearance" [] (None None) [save load];
        prop TextureContent: DataType Content in "Appearance" [] (None None) [save load];
        prop TextureLength: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop TextureMode: Enum TextureMode in "Appearance" [] (None None) [save load];
        prop Transparency: DataType NumberSequence in "Appearance" [] (None None) [save load] = d::number_sequence(&[(0.0, 0.5, 0.0), (1.0, 0.5, 0.0)]);
        prop WidthScale: DataType NumberSequence in "Emission" [] (None None) [save load] = d::number_sequence(&[(0.0, 1.0, 0.0), (1.0, 1.0, 0.0)]);
        fn Clear() -> Primitive null [] (None);
    }),
    class!(BloomEffect: PostEffect [] {
        prop Intensity: Primitive float in "State" [] (None None) [save load] = d::float(0.4);
        prop Size: Primitive float in "State" [] (None None) [save load] = d::float(24.0);
        prop Threshold: Primitive float in "State" [] (None None) [save load] = d::float(0.95);
    }),
    class!(BlurEffect: PostEffect [] {
        prop Size: Primitive float in "State" [] (None None) [save load] = d::float(24.0);
    }),
    class!(ChorusSoundEffect: SoundEffect [] {
        prop Depth: Primitive float in "State" [] (None None) [save load] = d::float(0.15);
        prop Mix: Primitive float in "State" [] (None None) [save load] = d::float(0.5);
        prop Rate: Primitive float in "State" [] (None None) [save load] = d::float(0.5);
    }),
    class!(ColorCorrectionEffect: PostEffect [] {
        prop Brightness: Primitive float in "State" [] (None None) [save load];
        prop ColorLutContent: DataType Content in "State" [] (None None) [save load];
        prop ColorLutIntensity: Primitive float in "State" [] (None None) [save load];
        prop Contrast: Primitive float in "State" [] (None None) [save load];
        prop Saturation: Primitive float in "State" [] (None None) [save load];
        prop TintColor: DataType Color3 in "State" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
    }),
    class!(ColorGradingEffect: PostEffect [] {
        prop TonemapperPreset: Enum TonemapperPreset in "State" [] (None None) [save load];
    }),
    class!(CompressorSoundEffect: SoundEffect [] {
        prop Attack: Primitive float in "State" [] (None None) [save load] = d::float(0.1);
        prop GainMakeup: Primitive float in "State" [] (None None) [save load];
        prop Ratio: Primitive float in "State" [] (None None) [save load] = d::float(40.0);
        prop Release: Primitive float in "State" [] (None None) [save load] = d::float(0.1);
        prop SideChain: Class Instance in "State" [] (None None) [save load];
        prop Threshold: Primitive float in "State" [] (None None) [save load] = d::float(-40.0);
    }),
    class!(CustomSoundEffect: SoundEffect [NotCreatable] {
    }),
    class!(Decal: FaceInstance [] {
        prop AutoLocalize: Primitive bool in "Localization" [] (None None) [save load] = d::boolean(true);
        prop Color3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop ColorMap: DataType ContentId in "Appearance" [NotReplicated] (None None) [];
        prop ColorMapContent: DataType Content in "Appearance" [NotReplicated] (None None) [];
        prop EmissiveMaskContent: DataType Content in "Appearance" [] (None None) [save load];
        prop EmissiveStrength: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop EmissiveTint: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop LocalTransparencyModifier: Primitive float in "Appearance" [Hidden NotReplicated] (None None) [];
        prop MetalnessMap: DataType ContentId in "Appearance" [Hidden] (None None) [save load];
        prop MetalnessMapContent: DataType Content in "Appearance" [] (None None) [save load];
        prop NormalMap: DataType ContentId in "Appearance" [Hidden] (None None) [save load];
        prop NormalMapContent: DataType Content in "Appearance" [] (None None) [save load];
        prop ResampleMode: Enum ResamplerMode in "Appearance" [] (None None) [save load];
        prop Rotation: Primitive float in "Appearance" [] (None None) [save load];
        prop RoughnessMap: DataType ContentId in "Appearance" [Hidden] (None None) [save load];
        prop RoughnessMapContent: DataType Content in "Appearance" [] (None None) [save load];
        prop Shiny: Primitive float in "Appearance" [NotReplicated Deprecated] (None None) [load];
        prop Specular: Primitive float in "Appearance" [NotReplicated Deprecated] (None None) [load];
        prop Texture: DataType ContentId in "Appearance" [] (None None) [save load];
        prop TextureContent: DataType Content in "Appearance" [] (None None) [save load];
        prop TexturePack: DataType ContentId in "Appearance" [] (RobloxSecurity RobloxSecurity) [save load];
        prop TexturePackContent: DataType Content in "Appearance" [] (RobloxSecurity RobloxSecurity) [save load];
        prop Transparency: Primitive float in "Appearance" [] (None None) [save load];
        prop UVOffset: DataType Vector2 in "Appearance" [] (None None) [save load];
        prop UVScale: DataType Vector2 in "Appearance" [] (None None) [save load] = d::vector2(1.0, 1.0);
        prop ZIndex: Primitive int in "Appearance" [] (None None) [save load] = d::int(1);
    }),
    class!(DepthOfFieldEffect: PostEffect [] {
        prop FarIntensity: Primitive float in "State" [] (None None) [save load] = d::float(0.75);
        prop FocusDistance: Primitive float in "State" [] (None None) [save load] = d::float(0.05);
        prop InFocusRadius: Primitive float in "State" [] (None None) [save load] = d::float(10.0);
        prop NearIntensity: Primitive float in "State" [] (None None) [save load] = d::float(0.75);
    }),
    class!(DistortionSoundEffect: SoundEffect [] {
        prop Level: Primitive float in "State" [] (None None) [save load] = d::float(0.75);
    }),
    class!(EchoSoundEffect: SoundEffect [] {
        prop Delay: Primitive float in "State" [] (None None) [save load] = d::float(1.0);
        prop DryLevel: Primitive float in "State" [] (None None) [save load];
        prop Feedback: Primitive float in "State" [] (None None) [save load] = d::float(0.5);
        prop WetLevel: Primitive float in "State" [] (None None) [save load];
    }),
    class!(EqualizerSoundEffect: SoundEffect [] {
        prop HighGain: Primitive float in "State" [] (None None) [save load];
        prop LowGain: Primitive float in "State" [] (None None) [save load] = d::float(-20.0);
        prop MidGain: Primitive float in "State" [] (None None) [save load] = d::float(-10.0);
    }),
    class!(FlangeSoundEffect: SoundEffect [] {
        prop Depth: Primitive float in "State" [] (None None) [save load] = d::float(0.45);
        prop Mix: Primitive float in "State" [] (None None) [save load] = d::float(0.85);
        prop Rate: Primitive float in "State" [] (None None) [save load] = d::float(5.0);
    }),
    class!(PitchShiftSoundEffect: SoundEffect [] {
        prop Octave: Primitive float in "State" [] (None None) [save load] = d::float(1.25);
    }),
    class!(PointLight: Light [] {
        prop Range: Primitive float in "Appearance" [] (None None) [save load] = d::float(8.0);
    }),
    class!(ReverbSoundEffect: SoundEffect [] {
        prop DecayTime: Primitive float in "State" [] (None None) [save load] = d::float(1.5);
        prop Density: Primitive float in "State" [] (None None) [save load] = d::float(1.0);
        prop Diffusion: Primitive float in "State" [] (None None) [save load] = d::float(1.0);
        prop DryLevel: Primitive float in "State" [] (None None) [save load] = d::float(-6.0);
        prop WetLevel: Primitive float in "State" [] (None None) [save load];
    }),
    class!(SpotLight: Light [] {
        prop Angle: Primitive float in "Appearance" [] (None None) [save load] = d::float(90.0);
        prop Face: Enum NormalId in "Appearance" [] (None None) [save load] = d::item("NormalId", 5);
        prop Range: Primitive float in "Appearance" [] (None None) [save load] = d::float(16.0);
    }),
    class!(SunRaysEffect: PostEffect [] {
        prop Intensity: Primitive float in "State" [] (None None) [save load] = d::float(0.25);
        prop Spread: Primitive float in "State" [] (None None) [save load] = d::float(1.0);
    }),
    class!(SurfaceLight: Light [] {
        prop Angle: Primitive float in "Appearance" [] (None None) [save load] = d::float(90.0);
        prop Face: Enum NormalId in "Appearance" [] (None None) [save load] = d::item("NormalId", 5);
        prop Range: Primitive float in "Appearance" [] (None None) [save load] = d::float(16.0);
    }),
    class!(TremoloSoundEffect: SoundEffect [] {
        prop Depth: Primitive float in "State" [] (None None) [save load] = d::float(1.0);
        prop Duty: Primitive float in "State" [] (None None) [save load] = d::float(0.5);
        prop Frequency: Primitive float in "State" [] (None None) [save load] = d::float(5.0);
    }),
    class!(AssetSoundEffect: CustomSoundEffect [NotCreatable] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        default Enabled = d::boolean(false);
    }),
    class!(ChannelSelectorSoundEffect: CustomSoundEffect [NotCreatable] {
        prop Channel: Primitive int in "State" [] (None None) [save load] = d::int(1);
    }),
    class!(Texture: Decal [] {
        prop OffsetStudsU: Primitive float in "Appearance" [] (None None) [save load];
        prop OffsetStudsV: Primitive float in "Appearance" [] (None None) [save load];
        prop StudsPerTileU: Primitive float in "Appearance" [] (None None) [save load] = d::float(2.0);
        prop StudsPerTileV: Primitive float in "Appearance" [] (None None) [save load] = d::float(2.0);
    }),
];
