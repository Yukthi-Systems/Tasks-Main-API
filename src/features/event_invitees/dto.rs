use super::model::InviteResponseStatus;
use serde::Deserialize;


type ChronoUtc = chrono::DateTime<chrono::Utc>;



#[derive(Deserialize)]
pub struct PubInviteeDto {
    pub task_id: i64,
    pub invitee_email: String,
}


#[derive(Deserialize)]
pub struct PubInviteResponseDto {
    pub response_status: InviteResponseStatus,
    pub response_info: serde_json::Value
}


/// Date range of the calendar, events overlapping it are returned
#[derive(Deserialize)]
pub struct MyInvitesDto {
    pub start_at: ChronoUtc,
    pub end_at: ChronoUtc,
}
