#[doc = "Register `INITIATOR` reader"]
pub type R = crate::R<InitiatorSpec>;
#[doc = "Field `PN` reader - "]
pub type PnR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn pn(&self) -> PnR {
        PnR::new(self.bits)
    }
}
#[doc = "Selected Channel Sounding Access Address used in the CS SYNC from Initiator to Reflector\n\nYou can [`read`](crate::Reg::read) this register and get [`initiator::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InitiatorSpec;
impl crate::RegisterSpec for InitiatorSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`initiator::R`](R) reader structure"]
impl crate::Readable for InitiatorSpec {}
#[doc = "`reset()` method sets INITIATOR to value 0"]
impl crate::Resettable for InitiatorSpec {}
