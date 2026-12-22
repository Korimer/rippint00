use std::ops::Deref;

pub struct AbsoluteUrl(String);
pub struct ScarUrl(String);
pub struct PageLocation(String);

const BASEURL: &str = "https://sw.eusv.net";
const SCARFMT: fn(ScarUrl) -> String = |scarurl| -> String { format!("{BASEURL}/scar/{}",*scarurl) };

impl AbsoluteUrl {
    pub fn new(local: ScarUrl) -> Self {
        AbsoluteUrl(SCARFMT(local))
    }
}

impl ScarUrl {
    pub fn new(urlsuffix: String) -> Self {
        ScarUrl(urlsuffix)
    }
}

impl Deref for AbsoluteUrl {
    type Target = String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl Deref for ScarUrl {
    type Target = String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl Deref for PageLocation {
    type Target = String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
