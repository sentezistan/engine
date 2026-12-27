class!(HttpService: Instance [NotCreatable Service] {
    prop HttpEnabled: Primitive bool in "Data" [] (None LocalUserSecurity) [save load];
    fn CreateWebStreamClient(streamClientType: Enum WebStreamClientType, requestOptions: Group Dictionary) -> ExternalClass WebStreamClient [] (None);
    fn GenerateGUID(wrapInCurlyBraces: Primitive bool = "true") -> Primitive string [] (None);
    fn GetHttpEnabled() -> Primitive bool [] (RobloxScriptSecurity);
    fn GetSecret(key: Primitive string) -> DataType Secret [] (None);
    fn JSONDecode(input: Primitive string) -> Group Variant [CustomLuaState] (None);
    fn JSONEncode(input: Group Variant) -> Primitive string [CustomLuaState] (None);
    fn UrlEncode(input: Primitive string) -> Primitive string [] (None);
    fn GetAsync(url: Group Variant, nocache: Primitive bool = "false", headers: Group Variant) -> Primitive string [Yields] (None);
    fn JSONDecodeAsync(input: Primitive string) -> Group Variant [Yields] (RobloxScriptSecurity);
    fn JSONEncodeAsync(obj: Group Variant) -> Primitive string [Yields] (RobloxScriptSecurity);
    fn PostAsync(url: Group Variant, data: Primitive string, content_type: Enum HttpContentType = "ApplicationJson", compress: Primitive bool = "false", headers: Group Variant) -> Primitive string [Yields] (None);
    fn RequestAsync(requestOptions: Group Dictionary) -> Group Dictionary [Yields] (None);
})
