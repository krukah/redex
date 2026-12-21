use markup::*;

/// One node's drawing in progress: its classes and attributes, in the order the fixtures record.
pub(crate) struct Draft {
    classes: Vec<Class>,
    attrs: Vec<Attr>,
}

impl Draft {
    pub(crate) fn new(classes: Vec<Class>, attrs: Vec<Attr>) -> Self {
        Self { classes, attrs }
    }

    pub(crate) fn into_parts(self) -> (Vec<Class>, Vec<Attr>) {
        let Self { classes, attrs } = self;
        (classes, attrs)
    }

    pub(crate) fn classes_mut(&mut self) -> &mut Vec<Class> {
        &mut self.classes
    }

    pub(crate) fn attrs_mut(&mut self) -> &mut Vec<Attr> {
        &mut self.attrs
    }
}
