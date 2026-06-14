#[repr(C)]
#[doc = "Unspecified"]
#[doc(alias = "RXGAIN")]
pub struct Rxgain {
    _reserved0: [u8; 0x04],
    config: Config,
}
impl Rxgain {
    #[doc = "0x04 - Override configuration of receiver gain control loop"]
    #[inline(always)]
    pub const fn config(&self) -> &Config {
        &self.config
    }
}
#[doc = "CONFIG (rw) register accessor: Override configuration of receiver gain control loop\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config`] module"]
#[doc(alias = "CONFIG")]
pub type Config = crate::Reg<config::ConfigSpec>;
#[doc = "Override configuration of receiver gain control loop"]
pub mod config;
