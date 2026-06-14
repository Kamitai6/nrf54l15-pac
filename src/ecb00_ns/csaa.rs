#[repr(C)]
#[doc = "Channel sounding access address scoring algorithm"]
#[doc(alias = "CSAA")]
pub struct Csaa {
    reflector: Reflector,
    initiator: Initiator,
    mode: Mode,
}
impl Csaa {
    #[doc = "0x00 - Selected Channel Sounding Access Address used in the CS SYNC from Reflector to Initiator"]
    #[inline(always)]
    pub const fn reflector(&self) -> &Reflector {
        &self.reflector
    }
    #[doc = "0x04 - Selected Channel Sounding Access Address used in the CS SYNC from Initiator to Reflector"]
    #[inline(always)]
    pub const fn initiator(&self) -> &Initiator {
        &self.initiator
    }
    #[doc = "0x08 - Operation modes"]
    #[inline(always)]
    pub const fn mode(&self) -> &Mode {
        &self.mode
    }
}
#[doc = "REFLECTOR (r) register accessor: Selected Channel Sounding Access Address used in the CS SYNC from Reflector to Initiator\n\nYou can [`read`](crate::Reg::read) this register and get [`reflector::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reflector`] module"]
#[doc(alias = "REFLECTOR")]
pub type Reflector = crate::Reg<reflector::ReflectorSpec>;
#[doc = "Selected Channel Sounding Access Address used in the CS SYNC from Reflector to Initiator"]
pub mod reflector;
#[doc = "INITIATOR (r) register accessor: Selected Channel Sounding Access Address used in the CS SYNC from Initiator to Reflector\n\nYou can [`read`](crate::Reg::read) this register and get [`initiator::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@initiator`] module"]
#[doc(alias = "INITIATOR")]
pub type Initiator = crate::Reg<initiator::InitiatorSpec>;
#[doc = "Selected Channel Sounding Access Address used in the CS SYNC from Initiator to Reflector"]
pub mod initiator;
#[doc = "MODE (rw) register accessor: Operation modes\n\nYou can [`read`](crate::Reg::read) this register and get [`mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mode`] module"]
#[doc(alias = "MODE")]
pub type Mode = crate::Reg<mode::ModeSpec>;
#[doc = "Operation modes"]
pub mod mode;
