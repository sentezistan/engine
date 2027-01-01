class!(FileSystemService: Instance [NotCreatable Service] {
    fn CreateDirectory(path: Primitive string) -> Primitive null [] (None);
    fn Exists(path: Primitive string) -> Primitive bool [] (None);
    fn ListDirectory(path: Primitive string) -> Group Array [] (None);
    fn ReadText(path: Primitive string) -> Primitive string [] (None);
    fn WriteText(path: Primitive string, text: Primitive string) -> Primitive null [] (None);
})
