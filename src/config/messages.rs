pub fn inform_member(server_name: String) -> String {
    format!(
        "Greetings, {} members! I am Censor, the new moderation bot for this server. All messages will now be monitored by me to ensure a safe and respectful environment. Please avoid using harsh language, adult content, or explicit material. Violations may result in a timeout or permanent ban.",
        server_name
    )
}

pub fn thanks_for_installation(server_name: String) -> String {
    format!(
        "Thank you for installing **Censor** on the {} Discord server! Your server is now protected by my advanced moderation system. My unique engine ensures blazing-fast algorithms and efficient AI methods. **Censor** is currently in beta, so expect regular updates from us.",
        server_name
    )
}
