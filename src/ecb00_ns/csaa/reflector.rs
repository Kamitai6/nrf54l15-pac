#[doc = "Register `REFLECTOR` reader"]
pub type R = crate::R<ReflectorSpec>;
#[doc = "Field `PN` reader - "]
pub type PnR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn pn(&self) -> PnR {
        PnR::new(self.bits)
    }
}
#[doc = "Selected Channel Sounding Access Address used in the CS SYNC from Reflector to Initiator\n\nYou can [`read`](crate::Reg::read) this register and get [`reflector::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReflectorSpec;
impl crate::RegisterSpec for ReflectorSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reflector::R`](R) reader structure"]
impl crate::Readable for ReflectorSpec {}
#[doc = "`reset()` method sets REFLECTOR to value 0"]
impl crate::Resettable for ReflectorSpec {}
