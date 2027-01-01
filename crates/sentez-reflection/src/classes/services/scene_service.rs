class!(SceneService: Instance [NotCreatable Service] {
    fn GetActiveScene() -> Class Instance [] (None);
    fn LoadScene(scene: Class Scene) -> Class Instance [] (None);
    fn UnloadScene() -> Primitive null [] (None);
    fn Keep(object: Class Instance) -> Primitive null [] (None);
    event SceneLoaded(root: Class Instance) [] (None);
    event SceneUnloaded() [] (None);
})
