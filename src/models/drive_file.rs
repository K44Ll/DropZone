use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct DriveFile {
    pub id: u64,
    pub user_id: u64,
    pub drive_file_id: String,
    pub name: String,
    pub mime_type: Option<String>,
    #[default]
    pub size: u64,
    pub web_view_link: Option<String>,
    pub share_token: Option<String>,
    pub shared_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
