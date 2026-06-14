#[doc = "Register `MODE` reader"]
pub type R = crate::R<ModeSpec>;
#[doc = "Register `MODE` writer"]
pub type W = crate::W<ModeSpec>;
#[doc = "Reverse the endianness on bit level for the ECB output, INITIATOR, and REFLECTOR registers\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bitreverse {
    #[doc = "0: Default endianness"]
    Default = 0,
    #[doc = "1: Reversed endianness"]
    Reversed = 1,
}
impl From<Bitreverse> for bool {
    #[inline(always)]
    fn from(variant: Bitreverse) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BITREVERSE` reader - Reverse the endianness on bit level for the ECB output, INITIATOR, and REFLECTOR registers"]
pub type BitreverseR = crate::BitReader<Bitreverse>;
impl BitreverseR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bitreverse {
        match self.bits {
            false => Bitreverse::Default,
            true => Bitreverse::Reversed,
        }
    }
    #[doc = "Default endianness"]
    #[inline(always)]
    pub fn is_default(&self) -> bool {
        *self == Bitreverse::Default
    }
    #[doc = "Reversed endianness"]
    #[inline(always)]
    pub fn is_reversed(&self) -> bool {
        *self == Bitreverse::Reversed
    }
}
#[doc = "Field `BITREVERSE` writer - Reverse the endianness on bit level for the ECB output, INITIATOR, and REFLECTOR registers"]
pub type BitreverseW<'a, REG> = crate::BitWriter<'a, REG, Bitreverse>;
impl<'a, REG> BitreverseW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Default endianness"]
    #[inline(always)]
    pub fn default(self) -> &'a mut crate::W<REG> {
        self.variant(Bitreverse::Default)
    }
    #[doc = "Reversed endianness"]
    #[inline(always)]
    pub fn reversed(self) -> &'a mut crate::W<REG> {
        self.variant(Bitreverse::Reversed)
    }
}
impl R {
    #[doc = "Bit 0 - Reverse the endianness on bit level for the ECB output, INITIATOR, and REFLECTOR registers"]
    #[inline(always)]
    pub fn bitreverse(&self) -> BitreverseR {
        BitreverseR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Reverse the endianness on bit level for the ECB output, INITIATOR, and REFLECTOR registers"]
    #[inline(always)]
    pub fn bitreverse(&mut self) -> BitreverseW<'_, ModeSpec> {
        BitreverseW::new(self, 0)
    }
}
#[doc = "Operation modes\n\nYou can [`read`](crate::Reg::read) this register and get [`mode::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mode::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ModeSpec;
impl crate::RegisterSpec for ModeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mode::R`](R) reader structure"]
impl crate::Readable for ModeSpec {}
#[doc = "`write(|w| ..)` method takes [`mode::W`](W) writer structure"]
impl crate::Writable for ModeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MODE to value 0"]
impl crate::Resettable for ModeSpec {}
