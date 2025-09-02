use crate::models::share::{ShareType, SocialPlatform};
use urlencoding::encode;

pub struct SocialSharing;

impl SocialSharing {
    pub fn generate_share_url(platform: SocialPlatform, url: &str, title: &str) -> String {
        let encoded_url = encode(url);
        let encoded_title = encode(title);
        
        match platform {
            SocialPlatform::WhatsApp => {
                format!("https://api.whatsapp.com/send?text={} {}", encoded_title, encoded_url)
            }
            SocialPlatform::Facebook => {
                format!("https://www.facebook.com/sharer/sharer.php?u={}", encoded_url)
            }
            SocialPlatform::Twitter => {
                format!("https://twitter.com/intent/tweet?text={}&url={}", encoded_title, encoded_url)
            }
            SocialPlatform::LinkedIn => {
                format!("https://www.linkedin.com/sharing/share-offsite/?url={}", encoded_url)
            }
            SocialPlatform::Telegram => {
                format!("https://t.me/share/url?url={}&text={}", encoded_url, encoded_title)
            }
            SocialPlatform::Reddit => {
                format!("https://reddit.com/submit?url={}&title={}", encoded_url, encoded_title)
            }
        }
    }
    
    pub fn generate_email_body(subject: &str, body: &str, url: &str) -> String {
        format!("mailto:?subject={}&body={}\n\n{}", 
            encode(subject), 
            encode(body), 
            encode(url))
    }
}