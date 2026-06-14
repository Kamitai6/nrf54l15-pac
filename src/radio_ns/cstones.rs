#[repr(C)]
#[doc = "Unspecified"]
#[doc(alias = "CSTONES")]
pub struct Cstones {
    mode: Mode,
    numsamples: Numsamples,
    nextfrequency: Nextfrequency,
    _reserved3: [u8; 0x08],
    faepeer: Faepeer,
    phaseshift: Phaseshift,
    numsamplescoeff: Numsamplescoeff,
    pct16: Pct16,
    magphasemean: Magphasemean,
    iqrawmean: Iqrawmean,
    magstd: Magstd,
    _reserved10: [u8; 0x04],
    ffoest: Ffoest,
    downsample: Downsample,
    _reserved12: [u8; 0x08],
    freqoffset: Freqoffset,
}
impl Cstones {
    #[doc = "0x00 - Selects the mode(s) that are activated on the start signal"]
    #[inline(always)]
    pub const fn mode(&self) -> &Mode {
        &self.mode
    }
    #[doc = "0x04 - Number of input samples at 2MHz sample rate"]
    #[inline(always)]
    pub const fn numsamples(&self) -> &Numsamples {
        &self.numsamples
    }
    #[doc = "0x08 - The value of FREQUENCY that will be used in the next step"]
    #[inline(always)]
    pub const fn nextfrequency(&self) -> &Nextfrequency {
        &self.nextfrequency
    }
    #[doc = "0x14 - FAEPEER (Frequency Actuation Error) of peer if known. Used during Mode 0 steps."]
    #[inline(always)]
    pub const fn faepeer(&self) -> &Faepeer {
        &self.faepeer
    }
    #[doc = "0x18 - Parameter used in TPM, provided by software"]
    #[inline(always)]
    pub const fn phaseshift(&self) -> &Phaseshift {
        &self.phaseshift
    }
    #[doc = "0x1c - Parameter used in TPM, provided by software"]
    #[inline(always)]
    pub const fn numsamplescoeff(&self) -> &Numsamplescoeff {
        &self.numsamplescoeff
    }
    #[doc = "0x20 - Mean magnitude and mean phase converted to IQ"]
    #[inline(always)]
    pub const fn pct16(&self) -> &Pct16 {
        &self.pct16
    }
    #[doc = "0x24 - Mean magnitude and phase of the signal before it is converted to PCT16"]
    #[inline(always)]
    pub const fn magphasemean(&self) -> &Magphasemean {
        &self.magphasemean
    }
    #[doc = "0x28 - Mean of IQ values"]
    #[inline(always)]
    pub const fn iqrawmean(&self) -> &Iqrawmean {
        &self.iqrawmean
    }
    #[doc = "0x2c - Magnitude standard deviation approximation"]
    #[inline(always)]
    pub const fn magstd(&self) -> &Magstd {
        &self.magstd
    }
    #[doc = "0x34 - FFO estimate"]
    #[inline(always)]
    pub const fn ffoest(&self) -> &Ffoest {
        &self.ffoest
    }
    #[doc = "0x38 - Turn on/off down sample of input IQ-signals"]
    #[inline(always)]
    pub const fn downsample(&self) -> &Downsample {
        &self.downsample
    }
    #[doc = "0x44 - Frequency offset estimate"]
    #[inline(always)]
    pub const fn freqoffset(&self) -> &Freqoffset {
        &self.freqoffset
    }
}
#[doc = "MODE (rw) register accessor: Selects the mode(s) that are activated on the start signal\n\nYou can [`read`](crate::Reg::read) this register and get [`mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mode`] module"]
#[doc(alias = "MODE")]
pub type Mode = crate::Reg<mode::ModeSpec>;
#[doc = "Selects the mode(s) that are activated on the start signal"]
pub mod mode;
#[doc = "NUMSAMPLES (rw) register accessor: Number of input samples at 2MHz sample rate\n\nYou can [`read`](crate::Reg::read) this register and get [`numsamples::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`numsamples::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@numsamples`] module"]
#[doc(alias = "NUMSAMPLES")]
pub type Numsamples = crate::Reg<numsamples::NumsamplesSpec>;
#[doc = "Number of input samples at 2MHz sample rate"]
pub mod numsamples;
#[doc = "NEXTFREQUENCY (rw) register accessor: The value of FREQUENCY that will be used in the next step\n\nYou can [`read`](crate::Reg::read) this register and get [`nextfrequency::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nextfrequency::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@nextfrequency`] module"]
#[doc(alias = "NEXTFREQUENCY")]
pub type Nextfrequency = crate::Reg<nextfrequency::NextfrequencySpec>;
#[doc = "The value of FREQUENCY that will be used in the next step"]
pub mod nextfrequency;
#[doc = "FAEPEER (rw) register accessor: FAEPEER (Frequency Actuation Error) of peer if known. Used during Mode 0 steps.\n\nYou can [`read`](crate::Reg::read) this register and get [`faepeer::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`faepeer::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@faepeer`] module"]
#[doc(alias = "FAEPEER")]
pub type Faepeer = crate::Reg<faepeer::FaepeerSpec>;
#[doc = "FAEPEER (Frequency Actuation Error) of peer if known. Used during Mode 0 steps."]
pub mod faepeer;
#[doc = "PHASESHIFT (rw) register accessor: Parameter used in TPM, provided by software\n\nYou can [`read`](crate::Reg::read) this register and get [`phaseshift::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`phaseshift::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@phaseshift`] module"]
#[doc(alias = "PHASESHIFT")]
pub type Phaseshift = crate::Reg<phaseshift::PhaseshiftSpec>;
#[doc = "Parameter used in TPM, provided by software"]
pub mod phaseshift;
#[doc = "NUMSAMPLESCOEFF (rw) register accessor: Parameter used in TPM, provided by software\n\nYou can [`read`](crate::Reg::read) this register and get [`numsamplescoeff::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`numsamplescoeff::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@numsamplescoeff`] module"]
#[doc(alias = "NUMSAMPLESCOEFF")]
pub type Numsamplescoeff = crate::Reg<numsamplescoeff::NumsamplescoeffSpec>;
#[doc = "Parameter used in TPM, provided by software"]
pub mod numsamplescoeff;
#[doc = "PCT16 (r) register accessor: Mean magnitude and mean phase converted to IQ\n\nYou can [`read`](crate::Reg::read) this register and get [`pct16::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pct16`] module"]
#[doc(alias = "PCT16")]
pub type Pct16 = crate::Reg<pct16::Pct16Spec>;
#[doc = "Mean magnitude and mean phase converted to IQ"]
pub mod pct16;
#[doc = "MAGPHASEMEAN (r) register accessor: Mean magnitude and phase of the signal before it is converted to PCT16\n\nYou can [`read`](crate::Reg::read) this register and get [`magphasemean::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magphasemean`] module"]
#[doc(alias = "MAGPHASEMEAN")]
pub type Magphasemean = crate::Reg<magphasemean::MagphasemeanSpec>;
#[doc = "Mean magnitude and phase of the signal before it is converted to PCT16"]
pub mod magphasemean;
#[doc = "IQRAWMEAN (r) register accessor: Mean of IQ values\n\nYou can [`read`](crate::Reg::read) this register and get [`iqrawmean::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iqrawmean`] module"]
#[doc(alias = "IQRAWMEAN")]
pub type Iqrawmean = crate::Reg<iqrawmean::IqrawmeanSpec>;
#[doc = "Mean of IQ values"]
pub mod iqrawmean;
#[doc = "MAGSTD (r) register accessor: Magnitude standard deviation approximation\n\nYou can [`read`](crate::Reg::read) this register and get [`magstd::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@magstd`] module"]
#[doc(alias = "MAGSTD")]
pub type Magstd = crate::Reg<magstd::MagstdSpec>;
#[doc = "Magnitude standard deviation approximation"]
pub mod magstd;
#[doc = "FFOEST (r) register accessor: FFO estimate\n\nYou can [`read`](crate::Reg::read) this register and get [`ffoest::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ffoest`] module"]
#[doc(alias = "FFOEST")]
pub type Ffoest = crate::Reg<ffoest::FfoestSpec>;
#[doc = "FFO estimate"]
pub mod ffoest;
#[doc = "DOWNSAMPLE (rw) register accessor: Turn on/off down sample of input IQ-signals\n\nYou can [`read`](crate::Reg::read) this register and get [`downsample::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`downsample::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@downsample`] module"]
#[doc(alias = "DOWNSAMPLE")]
pub type Downsample = crate::Reg<downsample::DownsampleSpec>;
#[doc = "Turn on/off down sample of input IQ-signals"]
pub mod downsample;
#[doc = "FREQOFFSET (r) register accessor: Frequency offset estimate\n\nYou can [`read`](crate::Reg::read) this register and get [`freqoffset::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@freqoffset`] module"]
#[doc(alias = "FREQOFFSET")]
pub type Freqoffset = crate::Reg<freqoffset::FreqoffsetSpec>;
#[doc = "Frequency offset estimate"]
pub mod freqoffset;
