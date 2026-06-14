#[doc = "Register `UUID[%s]` reader"]
pub type R = crate::R<UuidSpec>;
#[doc = "Field `UUID` reader - Device UUID \\[n\\]."]
pub type UuidR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Device UUID \\[n\\]."]
    #[inline(always)]
    pub fn uuid(&self) -> UuidR {
        UuidR::new(self.bits)
    }
}
#[doc = "Description collection: 128-bit Universally Unique IDentifier (UUID).\n\nYou can [`read`](crate::Reg::read) this register and get [`uuid::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UuidSpec;
impl crate::RegisterSpec for UuidSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`uuid::R`](R) reader structure"]
impl crate::Readable for UuidSpec {}
#[doc = "`reset()` method sets UUID[%s] to value 0xffff_ffff"]
impl crate::Resettable for UuidSpec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}
