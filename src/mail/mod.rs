mod email_changes;
mod from_site;
mod invitations;
mod manager_requests;
mod previews;
mod sign_in_code;
mod space_deletion;
mod test_email;

pub use email_changes::{
    ConfirmNewAddress, EmailAddressChanged, EmailAddressTaken, EmailChangeRequested, EmailChangeUndone,
};
pub use from_site::FromSite;
pub use invitations::{FirstManagerInvitation, SpaceInvitation};
pub use manager_requests::{Answer, ManagerAgreement, ManagerRequestAnswered, ManagerRequestDecided};
pub use previews::Preview;
pub use sign_in_code::SignInCode;
pub use space_deletion::{SpaceDeleted, SpaceRestored};
pub use test_email::TestEmail;

use crate::models::{ManagerChange, Role};
use crate::support::dates;
use crate::support::locale::Locale;

/// Every email of the application, for `/_dev/mail`. A test fails when one is missing.
pub fn previews() -> Vec<Preview> {
    vec![
        Preview::new(|| Ok(TestEmail::new("ann@example.com"))),
        Preview::new(|| Ok(SignInCode::new("K7MXR4"))),
        Preview::new(|| {
            Ok(ConfirmNewAddress::new(
                "https://example.com/profile/email/confirm?token=K7MXR4",
            ))
        }),
        Preview::new(|| Ok(EmailAddressTaken::new("ann@example.com"))),
        Preview::new(|| {
            Ok(EmailChangeRequested::new(
                "ann.roy@example.com",
                "https://example.com/profile",
            ))
        }),
        Preview::new(|| {
            Ok(EmailAddressChanged::new(
                "ann.roy@example.com",
                "https://example.com/profile/email/undo?token=K7MXR4",
            ))
        }),
        Preview::new(|| Ok(EmailChangeUndone)),
        Preview::new(|| {
            let date = dates::long("2027-01-30T00:00:00Z".parse()?, Locale::current());

            Ok(SpaceDeleted::new("Roy", date))
        }),
        Preview::new(|| Ok(SpaceRestored::new("Roy", "https://example.com/roy", false))),
        Preview::new(|| {
            Ok(SpaceInvitation::new(
                "Famille",
                "https://example.com/famille",
                "Ann Roy",
                Role::Member,
                "https://example.com/invitation?token=K7MXR4",
            ))
        }),
        Preview::new(|| {
            Ok(FirstManagerInvitation::new(
                "Famille",
                "https://example.com/famille",
                "Ann Roy",
                "https://example.com/invitation?token=K7MXR4",
            ))
        }),
        Preview::new(|| {
            Ok(ManagerAgreement::new(
                "Famille",
                "Ann Roy",
                ManagerChange::Removal,
                "https://example.com/famille/agreement/K7MXR4",
            ))
        }),
        Preview::new(|| {
            Ok(ManagerRequestAnswered::new(
                "Famille",
                "Sam Côté",
                ManagerChange::Member,
                Answer::Refused,
            ))
        }),
        Preview::new(|| {
            Ok(ManagerRequestDecided::new(
                "Famille",
                "Ann Roy",
                ManagerChange::Member,
                Answer::Approved,
            ))
        }),
    ]
}
