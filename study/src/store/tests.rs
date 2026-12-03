use super::*;
use crate::Entry;
use Kind::*;

struct Grant {
    org: &'static str,
    write: bool,
}
impl Scope for Grant {
    fn grant(&self) -> &'static str {
        "study.amend"
    }
    fn holds(&self, grant: &str, org: &str) -> Result<bool> {
        Ok(self.org == org && (self.write || matches!(grant, "study.get" | "study.outline")))
    }
}
const EDIT: Grant = Grant {
    org: "school",
    write: true,
};

fn make(s: &StudyStore, kind: Kind, parent: Option<&str>, after: Option<&str>) -> Result<String> {
    let title = StudyTitle::try_from(kind.name().to_owned()).unwrap();
    let doc = New {
        kind,
        parent,
        after,
        org: None,
        title: &title,
        body: None,
    };
    let StudyEvent::Created { id } = s.create(&EDIT, doc, &["school".into()])? else {
        panic!()
    };
    Ok(id)
}

fn rows(s: &StudyStore, id: &str) -> Vec<Entry> {
    let StudyEvent::Outline { items } = s.outline(&EDIT, Some(id), &[]).unwrap() else {
        panic!()
    };
    items
}

#[test]
fn only_earlier_kinds_can_be_parents_and_refusals_leave_no_trace() {
    let s = StudyStore::open(Path::new(":memory:")).unwrap();
    let course = make(&s, Course, None, None).unwrap();
    let unit = make(&s, Unit, Some(&course), None).unwrap();
    let lesson = make(&s, Lesson, Some(&course), None).unwrap();
    make(&s, Concept, Some(&unit), None).unwrap();
    let concept = make(&s, Concept, Some(&lesson), None).unwrap();
    let before = rows(&s, &course);
    for (kind, parent) in [
        (Course, Some(&course)),
        (Unit, Some(&lesson)),
        (Lesson, Some(&lesson)),
        (Concept, Some(&concept)),
        (Unit, None),
    ] {
        assert!(matches!(
            make(&s, kind, parent.map(String::as_str), None),
            Err(Failure::Refused("misplaced", _))
        ));
    }
    assert!(matches!(
        s.relocate(&EDIT, &course, Some(&lesson), None),
        Err(Failure::Refused("misplaced", _))
    ));
    assert_eq!(before, rows(&s, &course));
}

#[test]
fn order_path_and_subtree_survive_reopening() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("study.db");
    let s = StudyStore::open(&db).unwrap();
    let c = make(&s, Course, None, None).unwrap();
    let a = make(&s, Unit, Some(&c), None).unwrap();
    let b = make(&s, Unit, Some(&c), None).unwrap();
    let first = make(&s, Lesson, Some(&a), None).unwrap();
    let last = make(&s, Lesson, Some(&a), None).unwrap();
    let mid = make(&s, Lesson, Some(&a), Some(&first)).unwrap();
    let child = make(&s, Concept, Some(&mid), None).unwrap();
    s.relocate(&EDIT, &last, None, None).unwrap();
    assert_eq!(
        rows(&s, &a).iter().map(|e| &e.id).collect::<Vec<_>>(),
        [&a, &last, &first, &mid, &child]
    );
    s.relocate(&EDIT, &mid, Some(&b), None).unwrap();
    assert!(matches!(
        s.relocate(&EDIT, &b, Some(&child), None),
        Err(Failure::Refused("misplaced", _))
    ));
    assert!(matches!(
        s.relocate(&EDIT, &last, None, Some(&child)),
        Err(Failure::Refused("not_sibling", _))
    ));
    drop(s);
    let s = StudyStore::open(&db).unwrap();
    let StudyEvent::Document {
        path,
        children,
        previous,
        next,
        ..
    } = s.get(&EDIT, &mid).unwrap()
    else {
        panic!()
    };
    assert_eq!(path, [&c, &b, &mid].map(String::clone));
    assert_eq!(children, std::slice::from_ref(&child));
    assert_eq!((previous.as_ref(), next.as_ref()), (Some(&b), Some(&child)));
    assert!(matches!(s.delete(&EDIT, &b, false), Err(Failure::Refused("has_children", msg)) if msg.contains("2 descendants")));
    assert!(matches!(s.delete(&EDIT, &b, true), Ok(StudyEvent::Deleted { count: 3, .. })));
    assert_eq!(rows(&s, &c).iter().map(|e| &e.id).collect::<Vec<_>>(), [&c, &a, &last, &first]);
    assert!(matches!(s.delete(&EDIT, &last, false), Ok(StudyEvent::Deleted { count: 1, .. })));
}

#[test]
fn access_is_checked_for_each_document_and_sibling() {
    let s = StudyStore::open(Path::new(":memory:")).unwrap();
    let course = make(&s, Course, None, None).unwrap();
    let other = Grant { org: "other", write: true };
    let orgs = vec!["school".into(), "other".into()];
    let title = StudyTitle::try_from("Other".to_owned()).unwrap();
    let doc = New {
        kind: Course,
        parent: None,
        after: None,
        org: None,
        title: &title,
        body: None,
    };
    let StudyEvent::Created { id } = s.create(&other, doc, &orgs).unwrap() else {
        panic!()
    };
    let StudyEvent::Outline { items } = s.outline(&other, None, &orgs).unwrap() else {
        panic!()
    };
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].id, id);
    assert!(matches!(s.get(&other, &course), Err(Failure::NotFound)));
    assert!(matches!(s.outline(&other, Some(&course), &[]), Err(Failure::NotFound)));
    assert!(matches!(s.amend(&other, &course, Some(&title), None), Err(Failure::NotFound)));
    assert!(matches!(s.delete(&other, &course, true), Err(Failure::NotFound)));
    assert!(matches!(s.relocate(&other, &id, None, Some(&course)), Err(Failure::NotFound)));
    let viewer = Grant {
        org: "school",
        write: false,
    };
    assert!(s.get(&viewer, &course).is_ok());
    assert!(matches!(
        s.amend(&viewer, &course, Some(&title), None),
        Err(Failure::Refused("forbidden", _))
    ));
}
