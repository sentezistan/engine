use super::*;

impl DataModel {
    pub fn find_first_child(
        &self,
        id: InstanceId,
        name: &str,
        recursive: bool,
    ) -> Option<InstanceId> {
        let direct = self
            .children(id)
            .iter()
            .copied()
            .find(|c| self.name(*c) == name);
        if direct.is_some() || !recursive {
            return direct;
        }
        self.descendants(id)
            .into_iter()
            .find(|c| self.name(*c) == name)
    }

    pub fn find_first_child_of_class(&self, id: InstanceId, class: &str) -> Option<InstanceId> {
        self.children(id)
            .iter()
            .copied()
            .find(|c| self.class(*c) == Some(class))
    }

    pub fn find_first_child_which_is_a(
        &self,
        id: InstanceId,
        class: &str,
        recursive: bool,
    ) -> Option<InstanceId> {
        let pred = |c: &InstanceId| self.is_a(*c, class);
        if recursive {
            self.descendants(id).into_iter().find(pred)
        } else {
            self.children(id).iter().copied().find(pred)
        }
    }

    pub fn find_first_ancestor(&self, id: InstanceId, name: &str) -> Option<InstanceId> {
        let mut cur = self.parent(id);
        while let Some(p) = cur {
            if self.name(p) == name {
                return Some(p);
            }
            cur = self.parent(p);
        }
        None
    }

    pub fn find_first_ancestor_which_is_a(
        &self,
        id: InstanceId,
        class: &str,
    ) -> Option<InstanceId> {
        let mut cur = self.parent(id);
        while let Some(p) = cur {
            if self.is_a(p, class) {
                return Some(p);
            }
            cur = self.parent(p);
        }
        None
    }

    /// `Instance:GetFullName()`: dotted path excluding `game`.
    pub fn full_name(&self, id: InstanceId) -> String {
        let mut parts = vec![self.name(id).to_owned()];
        let mut cur = self.parent(id);
        while let Some(p) = cur {
            if p == self.root {
                break;
            }
            parts.push(self.name(p).to_owned());
            cur = self.parent(p);
        }
        parts.reverse();
        parts.join(".")
    }
}
