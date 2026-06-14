#[repr(C)]
#[doc = "Unspecified"]
#[doc(alias = "AUXDATA")]
pub struct Auxdata {
    cnf: [Cnf; 1],
}
impl Auxdata {
    #[doc = "0x00 - Description collection: AUXDATA configuration"]
    #[inline(always)]
    pub const fn cnf(&self, n: usize) -> &Cnf {
        &self.cnf[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00 - Description collection: AUXDATA configuration"]
    #[inline(always)]
    pub fn cnf_iter(&self) -> impl Iterator<Item = &Cnf> {
        self.cnf.iter()
    }
}
#[doc = "CNF (rw) register accessor: Description collection: AUXDATA configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`cnf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cnf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cnf`] module"]
#[doc(alias = "CNF")]
pub type Cnf = crate::Reg<cnf::CnfSpec>;
#[doc = "Description collection: AUXDATA configuration"]
pub mod cnf;
