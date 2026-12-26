//! Chat, teams, localisation and cross-server services.

use crate::schema::{d, ClassDef};

pub(in crate::classes) static CLASSES: &[ClassDef] = &[
    class!(BadgeService: Instance [NotCreatable Service] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        fn AwardBadge(userId: DataType User, badgeId: Primitive int64) -> Primitive bool [Yields Deprecated] (None);
        fn AwardBadgeAsync(userId: DataType User, badgeId: Primitive int64) -> Primitive bool [Yields] (None);
        fn CheckUserBadgesAsync(userId: DataType User, badgeIds: Group Array) -> Group Array [Yields] (None);
        fn GetBadgeInfoAsync(badgeId: Primitive int64) -> Group Dictionary [Yields] (None);
        fn GetUserBadgesAsync(userId: DataType User, badgeIds: Group Array) -> Group Array [Yields] (None);
        fn IsDisabled(badgeId: Primitive int64) -> Primitive bool [Yields Deprecated] (None);
        fn IsLegal(badgeId: Primitive int64) -> Primitive bool [Yields Deprecated] (None);
        fn UserHasBadge(userId: DataType User, badgeId: Primitive int64) -> Primitive bool [Yields Deprecated] (None);
        fn UserHasBadgeAsync(userId: DataType User, badgeId: Primitive int64) -> Primitive bool [Yields] (None);
    }),
    class!(Chat: Instance [NotCreatable Service NotReplicated] {
        prop BubbleChatEnabled: Primitive bool in "Behavior" [] (None None) [save load];
        prop IsAutoMigrated: Primitive bool in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop LoadDefaultChat: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        fn Chat(partOrCharacter: Class Instance, message: Primitive string, color: Enum ChatColor = "Blue") -> Primitive null [] (None);
        fn InvokeChatCallback(callbackType: Enum ChatCallbackType, callbackArguments: Group Tuple) -> Group Tuple [] (None);
        fn RegisterChatCallback(callbackType: Enum ChatCallbackType, callbackFunction: DataType Function) -> Primitive null [] (None);
        fn SetBubbleChatSettings(settings: Group Variant) -> Primitive null [] (None);
        fn CanUserChatAsync(userId: Primitive int64) -> Primitive bool [Yields] (None);
        fn CanUsersChatAsync(userIdFrom: Primitive int64, userIdTo: Primitive int64) -> Primitive bool [Yields] (None);
        fn FilterStringAsync(stringToFilter: Primitive string, playerFrom: Class Player, playerTo: Class Player) -> Primitive string [Yields] (None);
        fn FilterStringForBroadcast(stringToFilter: Primitive string, playerFrom: Class Player) -> Primitive string [Yields] (None);
        fn FilterStringForPlayerAsync(stringToFilter: Primitive string, playerToFilterFor: Class Player) -> Primitive string [Yields Deprecated] (None);
        event Chatted(part: Class Instance, message: Primitive string, color: Enum ChatColor) [] (None);
    }),
    class!(LocalizationService: Instance [NotCreatable Service NotReplicated] {
        prop RobloxLocaleId: Primitive string in "Localization" [ReadOnly NotReplicated] (None None) [];
        prop SystemLocaleId: Primitive string in "Localization" [ReadOnly NotReplicated] (None None) [];
        fn GetCorescriptLocalizations() -> DataType Instances [] (None);
        fn GetTableEntries(instance: Class Instance = "nil") -> Group Array [] (None);
        fn GetTranslatorForPlayer(player: Class Instance) -> Class Instance [Deprecated] (None);
        fn GetCountryRegionForPlayerAsync(player: Class Instance) -> Primitive string [Yields] (None);
        fn GetTranslatorForLocaleAsync(locale: Primitive string) -> Class Instance [Yields] (None);
        fn GetTranslatorForPlayerAsync(player: Class Instance) -> Class Instance [Yields] (None);
    }),
    class!(MessagingService: Instance [NotCreatable Service NotReplicated] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        fn PublishAsync(topic: Primitive string, message: Group Variant) -> Primitive null [Yields] (None);
        fn SubscribeAsync(topic: Primitive string, callback: DataType Function) -> DataType RBXScriptConnection [Yields] (None);
    }),
    class!(Teams: Instance [NotCreatable Service] {
        fn GetTeams() -> DataType Instances [] (None);
        fn RebalanceTeams() -> Primitive null [Deprecated] (None);
    }),
    class!(TeleportService: Instance [NotCreatable Service] {
        prop CustomizedTeleportUI: Primitive bool in "Data" [NotReplicated Deprecated] (None None) [load];
        fn Block() -> Primitive null [] (RobloxScriptSecurity);
        fn GetArrivingTeleportGui() -> Class Instance [] (None);
        fn GetLocalPlayerTeleportData() -> Group Variant [] (None);
        fn GetTeleportSetting(setting: Primitive string) -> Group Variant [] (None);
        fn SetTeleportGui(gui: Class Instance) -> Primitive null [] (None);
        fn SetTeleportSetting(setting: Primitive string, value: Group Variant) -> Primitive null [] (None);
        fn Teleport(placeId: Primitive int64, player: Class Instance = "nil", teleportData: Group Variant, customLoadingScreen: Class Instance = "nil") -> Primitive null [] (None);
        fn TeleportToPlaceInstance(placeId: Primitive int64, instanceId: Primitive string, player: Class Instance = "nil", spawnName: Primitive string = "", teleportData: Group Variant, customLoadingScreen: Class Instance = "nil") -> Primitive null [Deprecated] (None);
        fn TeleportToPrivateServer(placeId: Primitive int64, reservedServerAccessCode: Primitive string, players: DataType Instances, spawnName: Primitive string = "", teleportData: Group Variant, customLoadingScreen: Class Instance = "nil") -> Primitive null [Deprecated] (None);
        fn TeleportToSpawnByName(placeId: Primitive int64, spawnName: Primitive string, player: Class Instance = "nil", teleportData: Group Variant, customLoadingScreen: Class Instance = "nil") -> Primitive null [Deprecated] (None);
        fn GetPlayerPlaceInstanceAsync(userId: DataType User) -> Group Tuple [Yields] (None);
        fn PromptExperienceDetailsAsync(player: Class Player, universeId: Primitive int64) -> Enum PromptExperienceDetailsResult [Yields] (None);
        fn ReserveServer(placeId: Primitive int64) -> Group Tuple [Yields Deprecated] (None);
        fn ReserveServerAsync(placeId: Primitive int64) -> Group Tuple [Yields Deprecated] (None);
        fn TeleportAsync(placeId: Primitive int64, players: DataType Instances, teleportOptions: Class Instance = "nil") -> Class Instance [Yields] (None);
        fn TeleportPartyAsync(placeId: Primitive int64, players: DataType Instances, teleportData: Group Variant, customLoadingScreen: Class Instance = "nil") -> Primitive string [Yields Deprecated] (None);
        event LocalPlayerArrivedFromTeleport(loadingGui: Class Instance, dataTable: Group Variant) [] (None);
        event TeleportInitFailed(player: Class Instance, teleportResult: Enum TeleportResult, errorMessage: Primitive string, placeId: Primitive int64, teleportOptions: Class Instance) [] (None);
    }),
    class!(TextChatService: Instance [NotCreatable Service] {
        prop ChatTranslationEnabled: Primitive bool in "Data" [NotReplicated] (None None) [];
        prop ChatTranslationFTUXShown: Primitive bool in "Data" [Hidden NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save load] = d::boolean(true);
        prop ChatTranslationToggleEnabled: Primitive bool in "Data" [Hidden NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop ChatVersion: Enum ChatVersion in "Data" [] (None RobloxScriptSecurity) [save load];
        prop CreateDefaultCommands: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop CreateDefaultTextChannels: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop HasSeenDeprecationDialog: Primitive bool in "Data" [Hidden NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop IsLegacyChatDisabled: Primitive bool in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop PlatformIntegratedChat: Enum RolloutState in "Data" [] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        fn DisplayBubble(partOrCharacter: Class Instance, message: Primitive string) -> Primitive null [] (None);
        fn CanUserChatAsync(userId: DataType User) -> Primitive bool [Yields] (None);
        fn CanUsersChatAsync(userIdFrom: DataType User, userIdTo: DataType User) -> Primitive bool [Yields] (None);
        fn CanUsersDirectChatAsync(requesterUserId: DataType User, userIds: Group Array) -> Group Array [Yields] (None);
        fn GetChatGroupsAsync(players: DataType Instances) -> Group Array [Yields] (None);
        event BubbleDisplayed(partOrCharacter: Class Instance, textChatMessage: Class TextChatMessage) [] (None);
        event MessageReceived(textChatMessage: Class TextChatMessage) [] (None);
        event SendingMessage(textChatMessage: Class TextChatMessage) [] (None);
        callback OnBubbleAdded(message: Class TextChatMessage, adornee: Class Instance) -> Group Tuple [] (None);
        callback OnChatWindowAdded(message: Class TextChatMessage) -> Group Tuple [] (None);
        callback OnIncomingMessage(message: Class TextChatMessage) -> Group Tuple [] (None);
    }),
    class!(VoiceChatService: Instance [NotCreatable Service] {
        prop DefaultDistanceAttenuation: Enum VoiceChatDistanceAttenuationType in "Behavior" [] (None None) [save load];
        prop EnableDefaultVoice: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop EnableVoiceVolumeControls: Enum RolloutState in "Behavior" [] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop UseAudioApi: Enum AudioApiRollout in "Behavior" [] (None None) [save load] = d::item("AudioApiRollout", 1);
        fn GetChatGroupsAsync(players: DataType Instances) -> Group Array [Yields] (None);
        fn IsVoiceEnabledForUserIdAsync(userId: DataType User) -> Primitive bool [Yields] (None);
    }),
];
