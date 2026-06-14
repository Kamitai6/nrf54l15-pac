#[doc = "Register `CCADD` writer"]
pub type W = crate::W<CcaddSpec>;
#[doc = "Field `VALUE` writer - Count to add to CC\\[n\\]"]
pub type ValueW<'a, REG> = crate::FieldWriter<'a, REG, 31, u32>;
#[doc = "Configure the Capture/Compare register\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reference {
    #[doc = "0: Adds SYSCOUNTER value."]
    Syscounter = 0,
    #[doc = "1: Adds CC value."]
    Cc = 1,
}
impl From<Reference> for bool {
    #[inline(always)]
    fn from(variant: Reference) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `REFERENCE` writer - Configure the Capture/Compare register"]
pub type ReferenceW<'a, REG> = crate::BitWriter<'a, REG, Reference>;
impl<'a, REG> ReferenceW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Adds SYSCOUNTER value."]
    #[inline(always)]
    pub fn syscounter(self) -> &'a mut crate::W<REG> {
        self.variant(Reference::Syscounter)
    }
    #[doc = "Adds CC value."]
    #[inline(always)]
    pub fn cc(self) -> &'a mut crate::W<REG> {
        self.variant(Reference::Cc)
    }
}
impl W {
    #[doc = "Bits 0:30 - Count to add to CC\\[n\\]"]
    #[inline(always)]
    pub fn value(&mut self) -> ValueW<'_, CcaddSpec> {
        ValueW::new(self, 0)
    }
    #[doc = "Bit 31 - Configure the Capture/Compare register"]
    #[inline(always)]
    pub fn reference(&mut self) -> ReferenceW<'_, CcaddSpec> {
        ReferenceW::new(self, 31)
    }
}
#[doc = "Description cluster: Count to add to CC\\[n\\] when this register is written.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccadd::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CcaddSpec;
impl crate::RegisterSpec for CcaddSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`ccadd::W`](W) writer structure"]
impl crate::Writable for CcaddSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CCADD to value 0"]
impl crate::Resettable for CcaddSpec {}
