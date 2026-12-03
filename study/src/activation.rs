use crate::caller::{Caller, StudyRequest};
use crate::store::New;
use crate::{Kind, StudyActivation, StudyEvent, StudyId, StudyTitle};
use futures::Stream;
use menger_notes::NoteBody;
use menger_tickets_api::address::OrgId;
use plexus_rpc::macros as plexus_macros;

/// Ordered courses, units, lessons and concepts in an organization.
#[plexus_macros::activation(
    auth = "required",
    request = StudyRequest,
    typed_params,
    roles(viewer = ["get", "outline"], editor = [viewer, "create", "amend", "move", "delete"])
)]
impl StudyActivation {
    /// Create a document. A missing body starts with its kind's instructional headings.
    #[plexus_macros::method(group = "write")]
    #[allow(clippy::too_many_arguments)]
    pub async fn create(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        /// Course, unit, lesson or concept.
        kind: Kind,
        /// A nonblank title of at most 200 characters.
        title: StudyTitle,
        /// The parent document. Omit for a course.
        parent: Option<StudyId>,
        /// A course's organization. Defaults to the first writable one. Children inherit it.
        org: Option<OrgId>,
        /// Markdown, up to 2 MiB. An explicit empty body stays empty.
        body: Option<NoteBody>,
        /// Insert after this sibling. Defaults to last.
        after: Option<StudyId>,
    ) -> impl Stream<Item = StudyEvent> + Send + 'static {
        let list_orgs = parent.is_none() && kind == Kind::Course;
        self.answer(user, "study.create", list_orgs, move |s, access, orgs| {
            let doc = New {
                kind,
                title: &title,
                parent: parent.as_ref().map(StudyId::as_str),
                org: org.as_ref().map(OrgId::as_str),
                body: body.as_ref(),
                after: after.as_ref().map(StudyId::as_str),
            };
            s.create(access, doc, orgs)
        })
    }

    /// Get the document, its path and children, and its neighbors in the course.
    #[plexus_macros::method(group = "read")]
    pub async fn get(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        /// The document id.
        id: StudyId,
    ) -> impl Stream<Item = StudyEvent> + Send + 'static {
        self.answer(user, "study.get", false, move |s, access, _| s.get(access, id.as_str()))
    }

    /// Read a subtree in depth-first order, or list readable courses.
    #[plexus_macros::method(group = "read")]
    pub async fn outline(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        /// The root of the outline. Omit to list courses.
        id: Option<StudyId>,
    ) -> impl Stream<Item = StudyEvent> + Send + 'static {
        self.answer(user, "study.outline", id.is_none(), move |s, access, orgs| {
            s.outline(access, id.as_ref().map(StudyId::as_str), orgs)
        })
    }

    /// Replace the title, body or both.
    #[plexus_macros::method(group = "write")]
    pub async fn amend(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        /// The document id.
        id: StudyId,
        /// The new title.
        title: Option<StudyTitle>,
        /// The replacement markdown.
        body: Option<NoteBody>,
    ) -> impl Stream<Item = StudyEvent> + Send + 'static {
        self.answer(user, "study.amend", false, move |s, access, _| {
            s.amend(access, id.as_str(), title.as_ref(), body.as_ref())
        })
    }

    /// Move a document and its descendants together.
    #[plexus_macros::method(name = "move", group = "write")]
    pub async fn relocate(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        /// The document id.
        id: StudyId,
        /// The destination parent. Omit to keep the current parent.
        parent: Option<StudyId>,
        /// Place after this destination sibling. Omit to move to first place.
        after: Option<StudyId>,
    ) -> impl Stream<Item = StudyEvent> + Send + 'static {
        self.answer(user, "study.move", false, move |s, access, _| {
            s.relocate(
                access,
                id.as_str(),
                parent.as_ref().map(StudyId::as_str),
                after.as_ref().map(StudyId::as_str),
            )
        })
    }

    /// Delete a leaf, or explicitly remove its subtree.
    #[plexus_macros::method(group = "write")]
    pub async fn delete(
        &self,
        #[from_auth(self.callers.verify)] user: Caller,
        /// The document id.
        id: StudyId,
        /// Remove descendants too. Defaults to false.
        subtree: Option<bool>,
    ) -> impl Stream<Item = StudyEvent> + Send + 'static {
        self.answer(user, "study.delete", false, move |s, access, _| {
            s.delete(access, id.as_str(), subtree.unwrap_or(false))
        })
    }
}
