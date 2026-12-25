//! Scripts, values, folders and remotes.

use crate::schema::{d, ClassDef};

pub(super) static CLASSES: &[ClassDef] = &[
    class!(BaseRemoteEvent: Instance [NotCreatable] {
    }),
    class!(BindableEvent: Instance [] {
        fn Fire(arguments: Group Tuple) -> Primitive null [] (None);
        event Event(arguments: Group Tuple) [] (None);
    }),
    class!(BindableFunction: Instance [] {
        fn Invoke(arguments: Group Tuple) -> Group Tuple [Yields] (None);
        callback OnInvoke(arguments: Group Tuple) -> Group Tuple [] (None);
    }),
    class!(Configuration: Instance [] {
    }),
    class!(Folder: Instance [] {
        prop ExplorerIconContent: DataType Content in "Appearance" [] (None None) [save load];
        prop IconTint: DataType Color3 in "Appearance" [] (None None) [save load];
    }),
    class!(LuaSourceContainer: Instance [NotCreatable NotBrowsable] {
    }),
    class!(RemoteFunction: Instance [] {
        fn InvokeClient(player: Class Player, arguments: Group Tuple) -> Group Tuple [Yields] (None);
        fn InvokeServer(arguments: Group Tuple) -> Group Tuple [Yields] (None);
        callback OnClientInvoke(arguments: Group Tuple) -> Group Tuple [] (None);
        callback OnServerInvoke(player: Class Player, arguments: Group Tuple) -> Group Tuple [] (None);
    }),
    class!(ValueBase: Instance [NotCreatable] {
    }),
    class!(BaseScript: LuaSourceContainer [NotCreatable] {
        prop Disabled: Primitive bool in "Behavior" [] (None None) [save load];
        prop Enabled: Primitive bool in "Behavior" [NotReplicated] (None None) [];
        prop LinkedSource: DataType ContentId in "Data" [Deprecated] (None None) [save load];
        prop RunContext: Enum RunContext in "Behavior" [] (None None) [save load];
    }),
    class!(BinaryStringValue: ValueBase [] {
        event Changed(value: DataType BinaryString) [] (None);
    }),
    class!(BoolValue: ValueBase [] {
        prop Value: Primitive bool in "Data" [] (None None) [save load];
        event Changed(value: Primitive bool) [] (None);
        event changed(value: Primitive bool) [Deprecated] (None);
    }),
    class!(BrickColorValue: ValueBase [] {
        prop Value: DataType BrickColor in "Data" [] (None None) [save load] = d::int(194);
        event Changed(value: DataType BrickColor) [] (None);
        event changed(value: DataType BrickColor) [Deprecated] (None);
    }),
    class!(CFrameValue: ValueBase [] {
        prop Value: DataType CFrame in "Data" [] (None None) [save load];
        event Changed(value: DataType CFrame) [] (None);
        event changed(value: DataType CFrame) [Deprecated] (None);
    }),
    class!(Color3Value: ValueBase [] {
        prop Value: DataType Color3 in "Data" [] (None None) [save load];
        event Changed(value: DataType Color3) [] (None);
        event changed(value: DataType Color3) [Deprecated] (None);
    }),
    class!(DoubleConstrainedValue: ValueBase [Deprecated] {
        prop ConstrainedValue: Primitive double in "Data" [Hidden NotReplicated] (None None) [load];
        prop MaxValue: Primitive double in "Data" [] (None None) [save load] = d::float(1.0);
        prop MinValue: Primitive double in "Data" [] (None None) [save load];
        prop Value: Primitive double in "Data" [NotReplicated] (None None) [load];
        event Changed(value: Primitive double) [] (None);
        event changed(value: Primitive double) [Deprecated] (None);
    }),
    class!(IntConstrainedValue: ValueBase [Deprecated] {
        prop ConstrainedValue: Primitive int64 in "Data" [Hidden NotReplicated] (None None) [load];
        prop MaxValue: Primitive int64 in "Data" [] (None None) [save load] = d::int(10);
        prop MinValue: Primitive int64 in "Data" [] (None None) [save load];
        prop Value: Primitive int64 in "Data" [NotReplicated] (None None) [load];
        event Changed(value: Primitive int64) [] (None);
        event changed(value: Primitive int64) [Deprecated] (None);
    }),
    class!(IntValue: ValueBase [] {
        prop Value: Primitive int64 in "Data" [] (None None) [save load];
        event Changed(value: Primitive int64) [] (None);
        event changed(value: Primitive int64) [Deprecated] (None);
    }),
    class!(ModuleScript: LuaSourceContainer [] {
        prop LinkedSource: DataType ContentId in "Data" [Deprecated] (None None) [save load];
        prop Source: DataType ProtectedString in "Data" [] (None None) [save load];
    }),
    class!(NumberValue: ValueBase [] {
        prop Value: Primitive double in "Data" [] (None None) [save load];
        event Changed(value: Primitive double) [] (None);
        event changed(value: Primitive double) [Deprecated] (None);
    }),
    class!(ObjectValue: ValueBase [] {
        prop Value: Class Instance in "Data" [] (None None) [save load];
        event Changed(value: Class Instance) [] (None);
        event changed(value: Class Instance) [Deprecated] (None);
    }),
    class!(RayValue: ValueBase [] {
        prop Value: DataType Ray in "Data" [] (None None) [save load];
        event Changed(value: DataType Ray) [] (None);
        event changed(value: DataType Ray) [Deprecated] (None);
    }),
    class!(RemoteEvent: BaseRemoteEvent [] {
        fn FireAllClients(arguments: Group Tuple) -> Primitive null [] (None);
        fn FireClient(player: Class Player, arguments: Group Tuple) -> Primitive null [] (None);
        fn FireServer(arguments: Group Tuple) -> Primitive null [] (None);
        event OnClientEvent(arguments: Group Tuple) [] (None);
        event OnServerEvent(player: Class Player, arguments: Group Tuple) [] (None);
    }),
    class!(StringValue: ValueBase [] {
        prop Value: Primitive string in "Data" [] (None None) [save load];
        event Changed(value: Primitive string) [] (None);
        event changed(value: Primitive string) [Deprecated] (None);
    }),
    class!(UnreliableRemoteEvent: BaseRemoteEvent [] {
        fn FireAllClients(arguments: Group Tuple) -> Primitive null [] (None);
        fn FireClient(player: Class Player, arguments: Group Tuple) -> Primitive null [] (None);
        fn FireServer(arguments: Group Tuple) -> Primitive null [] (None);
        event OnClientEvent(arguments: Group Tuple) [] (None);
        event OnServerEvent(player: Class Player, arguments: Group Tuple) [] (None);
    }),
    class!(Vector3Value: ValueBase [] {
        prop Value: DataType Vector3 in "Data" [] (None None) [save load];
        event Changed(value: DataType Vector3) [] (None);
        event changed(value: DataType Vector3) [Deprecated] (None);
    }),
    class!(Script: BaseScript [] {
        prop Source: DataType ProtectedString in "Data" [] (None None) [save load];
    }),
    class!(LocalScript: Script [] {
    }),
];
