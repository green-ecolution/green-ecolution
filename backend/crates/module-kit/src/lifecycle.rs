//! How task modules take part when an inventory deletes or transfers one of
//! its objects: they may refuse, capture what they need before the write and
//! clean up after it.

use std::{
    collections::BTreeMap,
    fmt,
    future::Future,
    sync::{Arc, OnceLock},
};

use async_trait::async_trait;
use domain::{
    Id, RepositoryError,
    module::{ModuleActivationReader, ModuleKey},
    organization::Organization,
    target::{TargetKind, TargetRef},
};

use crate::{error::ServiceError, ports::TargetLifecycle};

/// One kind of an inventory's objects, named like a `TargetRef` without its id.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectKindRef {
    pub module: ModuleKey,
    pub kind: TargetKind,
}

impl ObjectKindRef {
    pub fn matches(&self, target: &TargetRef) -> bool {
        self.module == target.module && self.kind == target.kind
    }
}

impl fmt::Display for ObjectKindRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.module, self.kind)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectChange {
    Delete,
    Transfer { to: Id<Organization> },
}

/// How a participant takes part in one change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Participation {
    /// The participant's module is active in the object's organization. An
    /// inactive one was not asked and may only restore its own invariants.
    pub active: bool,
    /// The participant's module started the change itself and was not asked.
    pub initiated_by_self: bool,
}

#[async_trait]
pub trait ObjectParticipant: Send + Sync {
    /// Asked only while the participant's module is active in the object's
    /// organization and did not start the change. An error refuses the change
    /// and reaches the caller unchanged. Must have no side effects: it may be
    /// asked without the change following (`check_transfer` asks standalone,
    /// and a batch asks once up front and again when each object runs).
    async fn check(&self, _target: &TargetRef, _change: &ObjectChange) -> Result<(), ServiceError> {
        Ok(())
    }

    /// Runs before the inventory's write, so the participant can still read
    /// what the write removes. When a later step fails the prepared change is
    /// dropped without `finish`, so an inactive participant restores its
    /// invariants in `finish`, after the inventory's write. It may write here
    /// only what must happen before the inventory's write and is acceptable to
    /// keep if the delete later fails.
    async fn prepare(
        &self,
        target: &TargetRef,
        change: &ObjectChange,
        how: Participation,
    ) -> Result<Box<dyn PreparedChange>, ServiceError>;
}

#[async_trait]
pub trait PreparedChange: Send {
    /// Runs after the inventory's write. A failure is logged and does not undo
    /// the change.
    async fn finish(self: Box<Self>) -> Result<(), ServiceError>;
}

pub struct NothingToFinish;

#[async_trait]
impl PreparedChange for NothingToFinish {
    async fn finish(self: Box<Self>) -> Result<(), ServiceError> {
        Ok(())
    }
}

#[derive(Clone)]
pub struct Participant {
    pub object: ObjectKindRef,
    /// The module the participant belongs to, not the object's.
    pub module: ModuleKey,
    pub participant: Arc<dyn ObjectParticipant>,
}

#[derive(Debug, thiserror::Error)]
#[error("the object participants are already installed")]
pub struct ParticipantsAlreadyInstalled;

/// Filled once after every module is built: an inventory gets its lifecycle
/// before the tasks built on it register their participants.
#[derive(Clone, Default)]
pub struct ParticipantRegistry(Arc<OnceLock<Vec<Participant>>>);

impl ParticipantRegistry {
    pub fn installed(participants: Vec<Participant>) -> Self {
        let registry = Self::default();
        let _ = registry.0.set(participants);
        registry
    }

    pub fn install(
        &self,
        participants: Vec<Participant>,
    ) -> Result<(), ParticipantsAlreadyInstalled> {
        self.0
            .set(participants)
            .map_err(|_| ParticipantsAlreadyInstalled)
    }
}

/// Bound to the inventory it was handed to: it changes only that module's
/// objects, so a module cannot run the lifecycle of another's.
#[derive(Clone)]
pub struct ObjectLifecycle {
    core: Arc<dyn TargetLifecycle>,
    activation: Arc<dyn ModuleActivationReader>,
    participants: ParticipantRegistry,
    module: ModuleKey,
}

impl ObjectLifecycle {
    pub fn new(
        core: Arc<dyn TargetLifecycle>,
        activation: Arc<dyn ModuleActivationReader>,
        participants: ParticipantRegistry,
        module: ModuleKey,
    ) -> Self {
        Self {
            core,
            activation,
            participants,
            module,
        }
    }

    pub async fn delete<F, Fut>(
        &self,
        target: &TargetRef,
        owner: Id<Organization>,
        initiator: Option<&ModuleKey>,
        write: F,
    ) -> Result<(), ServiceError>
    where
        F: FnOnce() -> Fut + Send,
        Fut: Future<Output = Result<(), ServiceError>> + Send,
    {
        self.around(target, owner, ObjectChange::Delete, initiator, write)
            .await?;
        self.core.deleted(target).await
    }

    pub async fn transfer<F, Fut>(
        &self,
        target: &TargetRef,
        owner: Id<Organization>,
        to: Id<Organization>,
        initiator: Option<&ModuleKey>,
        write: F,
    ) -> Result<(), ServiceError>
    where
        F: FnOnce() -> Fut + Send,
        Fut: Future<Output = Result<(), ServiceError>> + Send,
    {
        self.around(
            target,
            owner,
            ObjectChange::Transfer { to },
            initiator,
            write,
        )
        .await?;
        self.core.transferred(target, to).await
    }

    /// Asks the participants as `transfer` would and changes nothing, so an
    /// inventory moving several objects can hear every refusal before it
    /// moves the first one.
    pub async fn check_transfer(
        &self,
        target: &TargetRef,
        owner: Id<Organization>,
        to: Id<Organization>,
        initiator: Option<&ModuleKey>,
    ) -> Result<(), ServiceError> {
        self.checked(target, owner, &ObjectChange::Transfer { to }, initiator)
            .await
            .map(drop)
    }

    /// The participants of `target`, each with how it takes part, after the
    /// asked ones agreed.
    async fn checked(
        &self,
        target: &TargetRef,
        owner: Id<Organization>,
        change: &ObjectChange,
        initiator: Option<&ModuleKey>,
    ) -> Result<Vec<(&Participant, Participation)>, ServiceError> {
        if target.module != self.module {
            return Err(RepositoryError::Internal(format!(
                "module {} ran the lifecycle of an object of {}",
                self.module, target.module
            ))
            .into());
        }
        let installed = self.participants.0.get().ok_or_else(|| {
            RepositoryError::Internal(
                "object participants used before startup installed them".into(),
            )
        })?;
        let involved: Vec<&Participant> = installed
            .iter()
            .filter(|p| p.object.matches(target))
            .collect();
        let states = if involved.is_empty() {
            BTreeMap::new()
        } else {
            self.activation.resolve(owner).await?
        };
        let involved: Vec<(&Participant, Participation)> = involved
            .into_iter()
            .map(|p| {
                let how = Participation {
                    active: states.get(&p.module).is_some_and(|s| s.active()),
                    initiated_by_self: initiator == Some(&p.module),
                };
                (p, how)
            })
            .collect();

        for (p, how) in &involved {
            if how.active && !how.initiated_by_self {
                p.participant.check(target, change).await?;
            }
        }
        Ok(involved)
    }

    async fn around<F, Fut>(
        &self,
        target: &TargetRef,
        owner: Id<Organization>,
        change: ObjectChange,
        initiator: Option<&ModuleKey>,
        write: F,
    ) -> Result<(), ServiceError>
    where
        F: FnOnce() -> Fut + Send,
        Fut: Future<Output = Result<(), ServiceError>> + Send,
    {
        let involved = self.checked(target, owner, &change, initiator).await?;
        let mut prepared = Vec::with_capacity(involved.len());
        for (p, how) in &involved {
            let finish = p.participant.prepare(target, &change, *how).await?;
            prepared.push((&p.module, finish));
        }

        write().await?;

        for (module, finish) in prepared {
            if let Err(error) = finish.finish().await {
                tracing::error!(
                    module = %module,
                    target_module = %target.module,
                    target_kind = %target.kind,
                    target_id = %target.id,
                    %error,
                    "a participant failed to finish after the object changed"
                );
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use uuid::Uuid;

    use super::*;
    use crate::{
        error::ModuleErrorKind,
        fakes::{FakeActivation, FakeTargets, TargetCall},
    };

    type Log = Arc<Mutex<Vec<String>>>;

    fn key(name: &str) -> ModuleKey {
        ModuleKey::new(name).unwrap()
    }

    fn item(id: Uuid) -> TargetRef {
        TargetRef::new("stock", "item", id).unwrap()
    }

    fn items() -> ObjectKindRef {
        ObjectKindRef {
            module: key("stock"),
            kind: TargetKind::new("item").unwrap(),
        }
    }

    fn in_crew() -> ServiceError {
        ServiceError::Module {
            kind: ModuleErrorKind::Conflict,
            code: "chore.item.in_crew",
            message: "the item is in a crew".into(),
        }
    }

    struct Recorder {
        name: &'static str,
        log: Log,
        veto: bool,
        fail_finish: bool,
        seen: Mutex<Vec<(ObjectChange, Participation)>>,
    }

    impl Recorder {
        fn new(name: &'static str, log: &Log) -> Self {
            Self {
                name,
                log: log.clone(),
                veto: false,
                fail_finish: false,
                seen: Mutex::new(Vec::new()),
            }
        }

        fn vetoing(self) -> Self {
            Self { veto: true, ..self }
        }

        fn failing_finish(self) -> Self {
            Self {
                fail_finish: true,
                ..self
            }
        }

        fn note(&self, step: &str) {
            self.log
                .lock()
                .unwrap()
                .push(format!("{}.{step}", self.name));
        }
    }

    struct Finish {
        name: &'static str,
        log: Log,
        fail: bool,
    }

    #[async_trait]
    impl PreparedChange for Finish {
        async fn finish(self: Box<Self>) -> Result<(), ServiceError> {
            self.log
                .lock()
                .unwrap()
                .push(format!("{}.finish", self.name));
            if self.fail { Err(in_crew()) } else { Ok(()) }
        }
    }

    #[async_trait]
    impl ObjectParticipant for Recorder {
        async fn check(&self, _: &TargetRef, _: &ObjectChange) -> Result<(), ServiceError> {
            self.note("check");
            if self.veto { Err(in_crew()) } else { Ok(()) }
        }

        async fn prepare(
            &self,
            _: &TargetRef,
            change: &ObjectChange,
            how: Participation,
        ) -> Result<Box<dyn PreparedChange>, ServiceError> {
            self.note("prepare");
            self.seen.lock().unwrap().push((*change, how));
            Ok(Box::new(Finish {
                name: self.name,
                log: self.log.clone(),
                fail: self.fail_finish,
            }))
        }
    }

    struct CoreLog(Log);

    #[async_trait]
    impl TargetLifecycle for CoreLog {
        async fn deleted(&self, _: &TargetRef) -> Result<(), ServiceError> {
            self.0.lock().unwrap().push("core.deleted".into());
            Ok(())
        }
        async fn transferred(
            &self,
            _: &TargetRef,
            _: Id<Organization>,
        ) -> Result<(), ServiceError> {
            self.0.lock().unwrap().push("core.transferred".into());
            Ok(())
        }
    }

    fn lifecycle(
        core: Arc<dyn TargetLifecycle>,
        activation: FakeActivation,
        participants: Vec<(&'static str, Arc<Recorder>)>,
    ) -> ObjectLifecycle {
        let participants = participants
            .into_iter()
            .map(|(module, recorder)| Participant {
                object: items(),
                module: key(module),
                participant: recorder,
            })
            .collect();
        ObjectLifecycle::new(
            core,
            Arc::new(activation),
            ParticipantRegistry::installed(participants),
            key("stock"),
        )
    }

    fn writing(log: &Log) -> impl FnOnce() -> std::future::Ready<Result<(), ServiceError>> + Send {
        let log = log.clone();
        move || {
            log.lock().unwrap().push("write".into());
            std::future::ready(Ok(()))
        }
    }

    fn entries(log: &Log) -> Vec<String> {
        log.lock().unwrap().clone()
    }

    #[tokio::test]
    async fn an_active_participant_can_refuse_and_nothing_runs() {
        let log = Log::default();
        let owner = Id::new_v7();
        let chore = Arc::new(Recorder::new("chore", &log).vetoing());
        let lifecycle = lifecycle(
            Arc::new(CoreLog(log.clone())),
            FakeActivation::default().active_in(key("chore"), [owner]),
            vec![("chore", chore.clone())],
        );

        let err = lifecycle
            .delete(&item(Uuid::now_v7()), owner, None, writing(&log))
            .await
            .unwrap_err();

        assert_eq!(err.code(), "chore.item.in_crew");
        assert!(matches!(err, ServiceError::Module { .. }));
        assert_eq!(entries(&log), ["chore.check"]);
    }

    #[tokio::test]
    async fn an_inactive_participant_is_not_asked_and_prepares_with_active_false() {
        let log = Log::default();
        let owner = Id::new_v7();
        let chore = Arc::new(Recorder::new("chore", &log).vetoing());
        let lifecycle = lifecycle(
            Arc::new(CoreLog(log.clone())),
            FakeActivation::default().active_in(key("chore"), [Id::new_v7()]),
            vec![("chore", chore.clone())],
        );

        lifecycle
            .delete(&item(Uuid::now_v7()), owner, None, writing(&log))
            .await
            .unwrap();

        assert_eq!(
            entries(&log),
            ["chore.prepare", "write", "chore.finish", "core.deleted"]
        );
        assert_eq!(
            chore.seen.lock().unwrap().as_slice(),
            [(
                ObjectChange::Delete,
                Participation {
                    active: false,
                    initiated_by_self: false,
                }
            )]
        );
    }

    #[tokio::test]
    async fn the_initiator_is_not_asked() {
        let log = Log::default();
        let owner = Id::new_v7();
        let chore = Arc::new(Recorder::new("chore", &log).vetoing());
        let other = Arc::new(Recorder::new("other", &log));
        let lifecycle = lifecycle(
            Arc::new(CoreLog(log.clone())),
            FakeActivation::default()
                .active_in(key("chore"), [owner])
                .active_in(key("other"), [owner]),
            vec![("chore", chore.clone()), ("other", other.clone())],
        );

        lifecycle
            .delete(
                &item(Uuid::now_v7()),
                owner,
                Some(&key("chore")),
                writing(&log),
            )
            .await
            .unwrap();

        assert_eq!(
            entries(&log),
            [
                "other.check",
                "chore.prepare",
                "other.prepare",
                "write",
                "chore.finish",
                "other.finish",
                "core.deleted"
            ]
        );
        assert_eq!(
            chore.seen.lock().unwrap()[0].1,
            Participation {
                active: true,
                initiated_by_self: true,
            }
        );
        assert_eq!(
            other.seen.lock().unwrap()[0].1,
            Participation {
                active: true,
                initiated_by_self: false,
            }
        );
    }

    #[tokio::test]
    async fn steps_run_check_prepare_write_finish_core() {
        let log = Log::default();
        let owner = Id::new_v7();
        let chore = Arc::new(Recorder::new("chore", &log));
        let lifecycle = lifecycle(
            Arc::new(CoreLog(log.clone())),
            FakeActivation::default().active_in(key("chore"), [owner]),
            vec![("chore", chore)],
        );

        lifecycle
            .delete(&item(Uuid::now_v7()), owner, None, writing(&log))
            .await
            .unwrap();

        assert_eq!(
            entries(&log),
            [
                "chore.check",
                "chore.prepare",
                "write",
                "chore.finish",
                "core.deleted"
            ]
        );
    }

    #[tokio::test]
    async fn a_participant_of_another_kind_takes_no_part() {
        let log = Log::default();
        let owner = Id::new_v7();
        let lifecycle = lifecycle(
            Arc::new(CoreLog(log.clone())),
            FakeActivation::default().active_in(key("chore"), [owner]),
            vec![("chore", Arc::new(Recorder::new("chore", &log).vetoing()))],
        );
        let crate_ = TargetRef::new("stock", "crate", Uuid::now_v7()).unwrap();

        lifecycle
            .delete(&crate_, owner, None, writing(&log))
            .await
            .unwrap();

        assert_eq!(entries(&log), ["write", "core.deleted"]);
    }

    #[tokio::test]
    async fn a_failing_finish_is_logged_and_the_change_stands() {
        let log = Log::default();
        let owner = Id::new_v7();
        let chore = Arc::new(Recorder::new("chore", &log).failing_finish());
        let lifecycle = lifecycle(
            Arc::new(CoreLog(log.clone())),
            FakeActivation::default().active_in(key("chore"), [owner]),
            vec![("chore", chore)],
        );

        lifecycle
            .delete(&item(Uuid::now_v7()), owner, None, writing(&log))
            .await
            .unwrap();

        assert_eq!(
            entries(&log),
            [
                "chore.check",
                "chore.prepare",
                "write",
                "chore.finish",
                "core.deleted"
            ]
        );
    }

    #[tokio::test]
    async fn a_failing_write_skips_finish_and_core() {
        let log = Log::default();
        let owner = Id::new_v7();
        let lifecycle = lifecycle(
            Arc::new(CoreLog(log.clone())),
            FakeActivation::default().active_in(key("chore"), [owner]),
            vec![("chore", Arc::new(Recorder::new("chore", &log)))],
        );

        let err = lifecycle
            .delete(&item(Uuid::now_v7()), owner, None, || {
                std::future::ready(Err(in_crew()))
            })
            .await
            .unwrap_err();

        assert_eq!(err.code(), "chore.item.in_crew");
        assert_eq!(entries(&log), ["chore.check", "chore.prepare"]);
    }

    #[tokio::test]
    async fn a_failing_core_part_fails_the_call() {
        let log = Log::default();
        let core = Arc::new(FakeTargets::failing());
        let lifecycle = lifecycle(core.clone(), FakeActivation::default(), vec![]);
        let target = item(Uuid::now_v7());

        let err = lifecycle
            .delete(&target, Id::new_v7(), None, writing(&log))
            .await
            .unwrap_err();

        assert!(matches!(err, ServiceError::Repository(_)), "{err}");
        assert_eq!(entries(&log), ["write"]);
        assert_eq!(core.calls(), [TargetCall::Deleted(target)]);
    }

    #[tokio::test]
    async fn transfer_hands_the_target_organization_to_the_core() {
        let log = Log::default();
        let (owner, to) = (Id::new_v7(), Id::new_v7());
        let core = Arc::new(FakeTargets::default());
        let chore = Arc::new(Recorder::new("chore", &log));
        let lifecycle = lifecycle(
            core.clone(),
            FakeActivation::default().active_in(key("chore"), [owner]),
            vec![("chore", chore.clone())],
        );
        let target = item(Uuid::now_v7());

        lifecycle
            .transfer(&target, owner, to, None, writing(&log))
            .await
            .unwrap();

        assert_eq!(core.calls(), [TargetCall::Transferred(target, to)]);
        assert_eq!(
            chore.seen.lock().unwrap()[0].0,
            ObjectChange::Transfer { to }
        );
        assert_eq!(
            entries(&log),
            ["chore.check", "chore.prepare", "write", "chore.finish"]
        );
    }

    #[tokio::test]
    async fn a_transfer_check_asks_like_the_transfer_and_changes_nothing() {
        let log = Log::default();
        let owner = Id::new_v7();
        let core = Arc::new(FakeTargets::default());
        let lifecycle = lifecycle(
            core.clone(),
            FakeActivation::default()
                .active_in(key("chore"), [owner])
                .active_in(key("other"), [owner]),
            vec![
                ("chore", Arc::new(Recorder::new("chore", &log).vetoing())),
                ("other", Arc::new(Recorder::new("other", &log))),
            ],
        );
        let target = item(Uuid::now_v7());

        let err = lifecycle
            .check_transfer(&target, owner, Id::new_v7(), None)
            .await
            .unwrap_err();
        lifecycle
            .check_transfer(&target, owner, Id::new_v7(), Some(&key("chore")))
            .await
            .unwrap();

        assert_eq!(err.code(), "chore.item.in_crew");
        assert_eq!(entries(&log), ["chore.check", "other.check"]);
        assert!(core.calls().is_empty());
    }

    #[tokio::test]
    async fn an_object_of_another_module_is_refused_before_anything_runs() {
        let log = Log::default();
        let owner = Id::new_v7();
        let core = Arc::new(FakeTargets::default());
        let lifecycle = lifecycle(
            core.clone(),
            FakeActivation::default().active_in(key("chore"), [owner]),
            vec![("chore", Arc::new(Recorder::new("chore", &log)))],
        );
        let foreign = TargetRef::new("other", "item", Uuid::now_v7()).unwrap();

        let deleted = lifecycle
            .delete(&foreign, owner, None, writing(&log))
            .await
            .unwrap_err();
        let moved = lifecycle
            .transfer(&foreign, owner, Id::new_v7(), None, writing(&log))
            .await
            .unwrap_err();

        assert!(matches!(deleted, ServiceError::Repository(_)), "{deleted}");
        assert!(matches!(moved, ServiceError::Repository(_)), "{moved}");
        assert!(entries(&log).is_empty());
        assert!(core.calls().is_empty());
    }

    #[tokio::test]
    async fn an_uninstalled_registry_refuses_before_writing() {
        let log = Log::default();
        let lifecycle = ObjectLifecycle::new(
            Arc::new(CoreLog(log.clone())),
            Arc::new(FakeActivation::default()),
            ParticipantRegistry::default(),
            key("stock"),
        );

        let err = lifecycle
            .delete(&item(Uuid::now_v7()), Id::new_v7(), None, writing(&log))
            .await
            .unwrap_err();

        assert!(matches!(err, ServiceError::Repository(_)), "{err}");
        assert!(entries(&log).is_empty());
    }
}
