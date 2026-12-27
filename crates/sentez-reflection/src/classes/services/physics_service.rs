class!(PhysicsService: Instance [NotCreatable Service] {
    fn CollisionGroupContainsPart(name: Primitive string, part: Class BasePart) -> Primitive bool [Deprecated] (None);
    fn CollisionGroupSetCollidable(name1: Primitive string, name2: Primitive string, collidable: Primitive bool) -> Primitive null [] (None);
    fn CollisionGroupsAreCollidable(name1: Primitive string, name2: Primitive string) -> Primitive bool [] (None);
    fn CreateCollisionGroup(name: Primitive string) -> Primitive int [Deprecated] (None);
    fn GetCollisionGroupId(name: Primitive string) -> Primitive int [Deprecated] (None);
    fn GetCollisionGroupName(name: Primitive int) -> Primitive string [Deprecated] (None);
    fn GetCollisionGroups() -> Group Array [Deprecated] (None);
    fn GetMaxCollisionGroups() -> Primitive int [] (None);
    fn GetRegisteredCollisionGroups() -> Group Array [] (None);
    fn IsCollisionGroupRegistered(name: Primitive string) -> Primitive bool [] (None);
    fn RegisterCollisionGroup(name: Primitive string) -> Primitive null [] (None);
    fn RemoveCollisionGroup(name: Primitive string) -> Primitive null [Deprecated] (None);
    fn RenameCollisionGroup(from: Primitive string, to: Primitive string) -> Primitive null [] (None);
    fn SetPartCollisionGroup(part: Class BasePart, name: Primitive string) -> Primitive null [Deprecated] (None);
    fn UnregisterCollisionGroup(name: Primitive string) -> Primitive null [] (None);
})
