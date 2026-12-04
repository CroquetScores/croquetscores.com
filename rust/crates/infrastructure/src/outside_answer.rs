//! Reading what a service outside the site answered, which is not trusted to be what was asked
//! for, nor to end.

/// The whole of an answer, or nothing where it could not be read or ran on past `most` bytes.
/// Read a piece at a time and stopped at the most, rather than trusting what the answer says of
/// its own length, which it need not say at all.
pub(crate) async fn read_at_most(response: &mut reqwest::Response, most: usize) -> Option<Vec<u8>> {
    let mut read = Vec::new();
    while let Some(piece) = response.chunk().await.ok()? {
        read.extend_from_slice(&piece);
        if read.len() > most {
            return None;
        }
    }
    Some(read)
}
