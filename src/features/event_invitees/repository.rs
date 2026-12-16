use super::model::{EventInvitee, MyEventInvite, PubEventInvitee};
use deadpool_postgres::Pool as PgPool;
use super::dto::{MyInvitesDto, PubInviteResponseDto};
use crate::errors::PgResult;
use uuid::Uuid;



pub async fn create_invite(db_pool: &PgPool, task_id: &i64, invitee_email: &str, random_validation_code: &Uuid) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            INSERT INTO event_invites (
                task_id,
                invitee_email,
                validation_code,
                response_info
            ) VALUES ($1, $2, $3, '{}'::jsonb)
            "#,
            &[
                task_id,
                &invitee_email,
                &random_validation_code,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn get_invitee(db_pool: &PgPool, task_id: &i64, invitee_email: &str) -> PgResult<Option<EventInvitee>> {
    let client = db_pool.get().await?;

    let row = client
        .query_opt(
            r#"
            SELECT task_id, invitee_email, validation_code, response_status, response_info, invited_at
            FROM event_invites
            WHERE task_id = $1 AND invitee_email = $2
            "#,
            &[task_id, &invitee_email],
        )
        .await?;

    Ok(row.map(EventInvitee::from))
}


pub async fn delete_invitee(db_pool: &PgPool, task_id: &i64, invitee_email: &str) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            DELETE FROM event_invites
            WHERE task_id = $1 AND invitee_email = $2
            "#,
            &[task_id, &invitee_email],
        )
        .await?;

    Ok(result)
}


pub async fn list_all_invitees(db_pool: &PgPool, task_id: &i64) -> PgResult<Vec<PubEventInvitee>> {
    let client = db_pool.get().await?;

    let rows = client
        .query(
            r#"
            SELECT invitee_email, response_status, response_info, invited_at
            FROM event_invites
            WHERE task_id = $1
            "#,
            &[task_id],
        )
        .await?;

    Ok(PubEventInvitee::from_rows(rows))
}


pub async fn update_invite_response(db_pool: &PgPool, validation_code: &Uuid, resp_dto: &PubInviteResponseDto) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE event_invites
            SET response_status = $1, response_info = $2
            WHERE validation_code = $3
            "#,
            &[
                &resp_dto.response_status,
                &resp_dto.response_info,
                validation_code,
            ],
        )
        .await?;

    Ok(result)
}


/// Events the user is invited to within the date range, except the ones they own
pub async fn list_my_invites(db_pool: &PgPool, user_id: &Uuid, email: &str, range: &MyInvitesDto) -> PgResult<Vec<MyEventInvite>> {
    let client = db_pool.get().await?;

    let rows = client
        .query(
            r#"
            SELECT
                t.task_id,
                t.title,
                t.description,
                t.task_status::TEXT AS task_status,
                t.start_at,
                t.end_at,
                owner.email AS organizer_email,
                ei.response_status,
                ei.response_info,
                ei.invited_at
            FROM event_invites ei
            JOIN tasks t ON t.task_id = ei.task_id
            JOIN users owner ON owner.user_id = t.owner_id
            WHERE LOWER(ei.invitee_email) = LOWER($1)
              AND t.owner_id <> $2
              AND t.start_at <= $4
              AND t.end_at >= $3
            ORDER BY t.start_at ASC, t.task_id ASC
            "#,
            &[&email, user_id, &range.start_at, &range.end_at],
        )
        .await?;

    Ok(MyEventInvite::from_rows(rows))
}
