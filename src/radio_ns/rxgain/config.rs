#[doc = "Register `CONFIG` reader"]
pub type R = crate::R<ConfigSpec>;
#[doc = "Register `CONFIG` writer"]
pub type W = crate::W<ConfigSpec>;
#[doc = "Field `AGCAAFOVERRIDE` reader - Override value for AAF"]
pub type AgcaafoverrideR = crate::FieldReader;
#[doc = "Field `AGCAAFOVERRIDE` writer - Override value for AAF"]
pub type AgcaafoverrideW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `AGCMIXOVERRIDE` reader - Override value for MIX"]
pub type AgcmixoverrideR = crate::BitReader;
#[doc = "Field `AGCMIXOVERRIDE` writer - Override value for MIX"]
pub type AgcmixoverrideW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AGCLNAOVERRIDE` reader - Override value for LNA"]
pub type AgclnaoverrideR = crate::FieldReader;
#[doc = "Field `AGCLNAOVERRIDE` writer - Override value for LNA"]
pub type AgclnaoverrideW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Enable AGC override\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agcoverridegain {
    #[doc = "0: AGC takes control over all gains"]
    NoOverride = 0,
    #[doc = "1: Manual control of AAF, MIX, and LNA gain settings"]
    Override = 1,
}
impl From<Agcoverridegain> for bool {
    #[inline(always)]
    fn from(variant: Agcoverridegain) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AGCOVERRIDEGAIN` reader - Enable AGC override"]
pub type AgcoverridegainR = crate::BitReader<Agcoverridegain>;
impl AgcoverridegainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Agcoverridegain {
        match self.bits {
            false => Agcoverridegain::NoOverride,
            true => Agcoverridegain::Override,
        }
    }
    #[doc = "AGC takes control over all gains"]
    #[inline(always)]
    pub fn is_no_override(&self) -> bool {
        *self == Agcoverridegain::NoOverride
    }
    #[doc = "Manual control of AAF, MIX, and LNA gain settings"]
    #[inline(always)]
    pub fn is_override(&self) -> bool {
        *self == Agcoverridegain::Override
    }
}
#[doc = "Field `AGCOVERRIDEGAIN` writer - Enable AGC override"]
pub type AgcoverridegainW<'a, REG> = crate::BitWriter<'a, REG, Agcoverridegain>;
impl<'a, REG> AgcoverridegainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "AGC takes control over all gains"]
    #[inline(always)]
    pub fn no_override(self) -> &'a mut crate::W<REG> {
        self.variant(Agcoverridegain::NoOverride)
    }
    #[doc = "Manual control of AAF, MIX, and LNA gain settings"]
    #[inline(always)]
    pub fn override_(self) -> &'a mut crate::W<REG> {
        self.variant(Agcoverridegain::Override)
    }
}
impl R {
    #[doc = "Bits 17:20 - Override value for AAF"]
    #[inline(always)]
    pub fn agcaafoverride(&self) -> AgcaafoverrideR {
        AgcaafoverrideR::new(((self.bits >> 17) & 0x0f) as u8)
    }
    #[doc = "Bit 21 - Override value for MIX"]
    #[inline(always)]
    pub fn agcmixoverride(&self) -> AgcmixoverrideR {
        AgcmixoverrideR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:23 - Override value for LNA"]
    #[inline(always)]
    pub fn agclnaoverride(&self) -> AgclnaoverrideR {
        AgclnaoverrideR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 28 - Enable AGC override"]
    #[inline(always)]
    pub fn agcoverridegain(&self) -> AgcoverridegainR {
        AgcoverridegainR::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 17:20 - Override value for AAF"]
    #[inline(always)]
    pub fn agcaafoverride(&mut self) -> AgcaafoverrideW<'_, ConfigSpec> {
        AgcaafoverrideW::new(self, 17)
    }
    #[doc = "Bit 21 - Override value for MIX"]
    #[inline(always)]
    pub fn agcmixoverride(&mut self) -> AgcmixoverrideW<'_, ConfigSpec> {
        AgcmixoverrideW::new(self, 21)
    }
    #[doc = "Bits 22:23 - Override value for LNA"]
    #[inline(always)]
    pub fn agclnaoverride(&mut self) -> AgclnaoverrideW<'_, ConfigSpec> {
        AgclnaoverrideW::new(self, 22)
    }
    #[doc = "Bit 28 - Enable AGC override"]
    #[inline(always)]
    pub fn agcoverridegain(&mut self) -> AgcoverridegainW<'_, ConfigSpec> {
        AgcoverridegainW::new(self, 28)
    }
}
#[doc = "Override configuration of receiver gain control loop\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ConfigSpec;
impl crate::RegisterSpec for ConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`config::R`](R) reader structure"]
impl crate::Readable for ConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`config::W`](W) writer structure"]
impl crate::Writable for ConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CONFIG to value 0x8012_30c3"]
impl crate::Resettable for ConfigSpec {
    const RESET_VALUE: u32 = 0x8012_30c3;
}
