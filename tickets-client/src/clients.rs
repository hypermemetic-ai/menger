use crate::{address::OrgId, orgs::OrgsEvent, queue::Urgency, types::*, vocab::*};

mod inputs {
    use super::*;
    crate::declare_inputs!("any()");
}
pub use inputs::InputsClient;

mod commits {
    use super::*;
    crate::declare_commits!("any()");
}
pub use commits::CommitsClient;

mod nav {
    use super::*;
    crate::declare_nav!("any()");
}
pub use nav::NavClient;

mod filters {
    use super::*;
    crate::declare_filters!("any()");
}
pub use filters::FiltersClient;

mod work {
    use super::*;
    crate::declare_work!("any()");
}
pub use work::WorkClient;

mod subtasks {
    use super::*;
    crate::declare_subtasks!("any()");
}
pub use subtasks::SubtasksClient;

mod revisions {
    use super::*;
    crate::declare_revisions!("any()");
}
pub use revisions::RevisionsClient;

crate::declare_tickets!("any()");
crate::declare_orgs!("any()");
