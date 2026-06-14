#[doc = "Register `CNF[%s]` reader"]
pub type R = crate::R<CnfSpec>;
#[doc = "Register `CNF[%s]` writer"]
pub type W = crate::W<CnfSpec>;
#[doc = "Acquisition mode\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Acqmode {
    #[doc = "7: Baseband Channel Sounding RTT Data"]
    Rtt = 7,
}
impl From<Acqmode> for u8 {
    #[inline(always)]
    fn from(variant: Acqmode) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Acqmode {
    type Ux = u8;
}
impl crate::IsEnum for Acqmode {}
#[doc = "Field `ACQMODE` reader - Acquisition mode"]
pub type AcqmodeR = crate::FieldReader<Acqmode>;
impl AcqmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Acqmode> {
        match self.bits {
            7 => Some(Acqmode::Rtt),
            _ => None,
        }
    }
    #[doc = "Baseband Channel Sounding RTT Data"]
    #[inline(always)]
    pub fn is_rtt(&self) -> bool {
        *self == Acqmode::Rtt
    }
}
#[doc = "Field `ACQMODE` writer - Acquisition mode"]
pub type AcqmodeW<'a, REG> = crate::FieldWriter<'a, REG, 5, Acqmode>;
impl<'a, REG> AcqmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Baseband Channel Sounding RTT Data"]
    #[inline(always)]
    pub fn rtt(self) -> &'a mut crate::W<REG> {
        self.variant(Acqmode::Rtt)
    }
}
impl R {
    #[doc = "Bits 0:4 - Acquisition mode"]
    #[inline(always)]
    pub fn acqmode(&self) -> AcqmodeR {
        AcqmodeR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - Acquisition mode"]
    #[inline(always)]
    pub fn acqmode(&mut self) -> AcqmodeW<'_, CnfSpec> {
        AcqmodeW::new(self, 0)
    }
}
#[doc = "Description collection: AUXDATA configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`cnf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cnf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CnfSpec;
impl crate::RegisterSpec for CnfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cnf::R`](R) reader structure"]
impl crate::Readable for CnfSpec {}
#[doc = "`write(|w| ..)` method takes [`cnf::W`](W) writer structure"]
impl crate::Writable for CnfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CNF[%s] to value 0"]
impl crate::Resettable for CnfSpec {}
