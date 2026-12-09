use crate::common::AccountType; 

service_sdk::macros::use_my_sb_entity_protobuf_model!();
#[derive(Clone, PartialEq, ::prost::Message)]
#[my_sb_entity_protobuf_model(topic_id = "trader-account-status-update")]
pub struct TraderAccountStatusUpdateSbModel {
    #[prost(message, tag = "1")]
    pub event: Option<TraderAccountStatusUpdateBodySbModel>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub struct TraderAccountStatusUpdateBodySbModel {
    #[prost(string, tag = "1")]
    pub trader_account_id: String,

    #[prost(int32, tag = "2")]
    pub platform_id: i32,

    #[prost(enumeration = "AccountType", tag = "3")]
    pub account_type: i32,

    #[prost(enumeration="TraderAccountStatus", tag = "4")]
    pub status: i32 ,

    #[prost(string, tag = "5")]
    pub brand: String,

    #[prost(string, tag = "6")]
    pub client_id: String,

    #[prost(int32, tag = "7")]
    pub phase: i32,

    #[prost(string, tag = "8")]
    pub trader_account_aggregated_id: String,

    #[prost(string, tag = "9")]
    pub trading_package_id: String,

    #[prost(int64, tag = "10")]
    pub e_tag: i64,

    // Tag 11 is retired (TraderAccountType account_type, removed 2024-04): do not reuse it.

    #[prost(enumeration="TraderPackagePhaseType", tag = "12")]
    pub phase_type: i32,

    #[prost(string, tag = "13")]
    pub order_id: String,

    /// When the event happened, unix microseconds; 0 when the publisher did not set it.
    #[prost(int64, tag = "14")]
    pub event_time: i64,

    /// PROP25-2751: a TrialPass account closed as passed. Status StageCompleted since PROP25-2894,
    /// Disabled before it (events from before that release). Carried here because the event is
    /// published before the account row is saved, so a lookup may still read the old row.
    /// False everywhere else, including every other path that closes an account.
    #[prost(bool, tag = "15")]
    pub trial_passed: bool,

    /// PROP25-2894: what kind of completion a StageCompleted is. Normal (0): everything that
    /// follows a StageCompleted today follows it. Any other value is a special completion that
    /// must not get those reactions unless a consumer handles it explicitly. Meaningless for other
    /// statuses. Read it with `is_normal_stage_completion` or `stage_completion_kind_checked`,
    /// never with the generated getter `stage_completion_kind()`, which reads an unknown kind as
    /// Normal.
    #[prost(enumeration = "StageCompletionKind", tag = "16")]
    pub stage_completion_kind: i32,
}

impl TraderAccountStatusUpdateBodySbModel {
    /// A StageCompleted that gets every reaction a StageCompleted gets today: next phase, KYC,
    /// certificate, "phase passed" email and notification.
    ///
    /// Compares the raw value on purpose: prost's getter turns a value this build does not know
    /// into the default variant (Normal), so a kind added later would pass for a normal completion
    /// in every consumer built before it. The raw comparison treats it as special instead.
    pub fn is_normal_stage_completion(&self) -> bool {
        self.status == TraderAccountStatus::StageCompleted as i32
            && self.stage_completion_kind == StageCompletionKind::Normal as i32
    }

    /// The completion kind, or None for a kind this build does not know. Use it to match on kinds:
    /// the None arm is where a kind added later lands, instead of being read as Normal.
    pub fn stage_completion_kind_checked(&self) -> Option<StageCompletionKind> {
        StageCompletionKind::try_from(self.stage_completion_kind).ok()
    }
}

/// PROP25-2894: kinds of StageCompleted, see `stage_completion_kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum StageCompletionKind {
    /// Completion as it has always been handled.
    Normal = 0,
    /// A passed TrialPass account: closed, no next phase, no reactions of a passed phase.
    TrialPass = 1,
}

impl StageCompletionKind {
    pub fn as_str_name(&self) -> &'static str {
        match self {
            StageCompletionKind::Normal => "Normal",
            StageCompletionKind::TrialPass => "TrialPass",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum TraderAccountStatus {
    New = 0,
    Active = 1,
    Disabled = 2,
    StageCompleted = 3,
    Blocked = 4,
}

impl TraderAccountStatus {
    pub fn as_str_name(&self) -> &'static str {
        match self {
            TraderAccountStatus::New => "New",
            TraderAccountStatus::Active => "Active",
            TraderAccountStatus::Disabled => "Disabled",
            TraderAccountStatus::StageCompleted => "StageCompleted",
            TraderAccountStatus::Blocked => "Blocked",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum TraderPackagePhaseType {
    Phase1 = 0,
    Phase2 = 1,
    Phase3 = 2,
    InstantFunding = 3,
}

impl TraderPackagePhaseType {
    pub fn as_str_name(&self) -> &'static str {
        match self {
            TraderPackagePhaseType::Phase1 => "Phase1",
            TraderPackagePhaseType::Phase2 => "Phase2",
            TraderPackagePhaseType::Phase3 => "Phase3",
            TraderPackagePhaseType::InstantFunding => "InstantFunding",
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use ::prost::Message;

    fn event(
        status: TraderAccountStatus,
        stage_completion_kind: i32,
    ) -> TraderAccountStatusUpdateBodySbModel {
        TraderAccountStatusUpdateBodySbModel {
            status: status as i32,
            stage_completion_kind,
            ..Default::default()
        }
    }

    #[test]
    fn stage_completed_with_normal_kind_is_normal_completion() {
        let evt = event(
            TraderAccountStatus::StageCompleted,
            StageCompletionKind::Normal as i32,
        );

        assert!(evt.is_normal_stage_completion());
    }

    #[test]
    fn trial_pass_is_not_normal_completion() {
        let evt = event(
            TraderAccountStatus::StageCompleted,
            StageCompletionKind::TrialPass as i32,
        );

        assert!(!evt.is_normal_stage_completion());
    }

    #[test]
    fn kind_unknown_to_this_build_is_not_normal_completion() {
        let evt = event(TraderAccountStatus::StageCompleted, 99);

        // The getter falls back to Normal for a value it does not know; the check must not.
        assert_eq!(evt.stage_completion_kind(), StageCompletionKind::Normal);
        assert!(!evt.is_normal_stage_completion());
    }

    #[test]
    fn other_statuses_are_not_normal_completion() {
        for status in [
            TraderAccountStatus::New,
            TraderAccountStatus::Active,
            TraderAccountStatus::Disabled,
            TraderAccountStatus::Blocked,
        ] {
            assert!(!event(status, StageCompletionKind::Normal as i32).is_normal_stage_completion());
        }
    }

    #[test]
    fn checked_kind_is_none_for_a_kind_unknown_to_this_build() {
        let unknown = event(TraderAccountStatus::StageCompleted, 99);
        let trial = event(
            TraderAccountStatus::StageCompleted,
            StageCompletionKind::TrialPass as i32,
        );
        let normal = event(TraderAccountStatus::StageCompleted, 0);

        assert_eq!(unknown.stage_completion_kind_checked(), None);
        assert_eq!(
            trial.stage_completion_kind_checked(),
            Some(StageCompletionKind::TrialPass)
        );
        assert_eq!(
            normal.stage_completion_kind_checked(),
            Some(StageCompletionKind::Normal)
        );
    }

    #[test]
    fn event_without_the_field_decodes_as_normal() {
        // A publisher built before PROP25-2894 never writes tag 16.
        let old = event(TraderAccountStatus::StageCompleted, 0);
        let bytes = old.encode_to_vec();

        let decoded = TraderAccountStatusUpdateBodySbModel::decode(bytes.as_slice()).unwrap();

        assert_eq!(decoded.stage_completion_kind, 0);
        assert!(decoded.is_normal_stage_completion());
    }

    #[test]
    fn kind_round_trips_through_protobuf() {
        let mut evt = event(
            TraderAccountStatus::StageCompleted,
            StageCompletionKind::TrialPass as i32,
        );
        evt.trial_passed = true;

        let decoded =
            TraderAccountStatusUpdateBodySbModel::decode(evt.encode_to_vec().as_slice()).unwrap();

        assert_eq!(decoded, evt);
        assert_eq!(
            decoded.stage_completion_kind(),
            StageCompletionKind::TrialPass
        );
    }
}
