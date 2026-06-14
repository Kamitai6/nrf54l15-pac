#[doc = "Register `DBCCORR` reader"]
pub type R = crate::R<DbccorrSpec>;
#[doc = "Register `DBCCORR` writer"]
pub type W = crate::W<DbccorrSpec>;
#[doc = "Field `TH` reader - Correlation threshold"]
pub type ThR = crate::FieldReader;
#[doc = "Field `TH` writer - Correlation threshold"]
pub type ThW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Correlation threshold"]
    #[inline(always)]
    pub fn th(&self) -> ThR {
        ThR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Correlation threshold"]
    #[inline(always)]
    pub fn th(&mut self) -> ThW<'_, DbccorrSpec> {
        ThW::new(self, 0)
    }
}
#[doc = "Correlator thresholds\n\nYou can [`read`](crate::Reg::read) this register and get [`dbccorr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbccorr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbccorrSpec;
impl crate::RegisterSpec for DbccorrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbccorr::R`](R) reader structure"]
impl crate::Readable for DbccorrSpec {}
#[doc = "`write(|w| ..)` method takes [`dbccorr::W`](W) writer structure"]
impl crate::Writable for DbccorrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DBCCORR to value 0x1fff_ff90"]
impl crate::Resettable for DbccorrSpec {
    const RESET_VALUE: u32 = 0x1fff_ff90;
}
