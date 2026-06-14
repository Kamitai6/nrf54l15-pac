#[doc = "Register `INTENSET01` reader"]
pub type R = crate::R<Intenset01Spec>;
#[doc = "Register `INTENSET01` writer"]
pub type W = crate::W<Intenset01Spec>;
#[doc = "Write '1' to enable interrupt for event PLLREADY\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pllready {
    #[doc = "0: Read: Disabled"]
    Disabled = 0,
    #[doc = "1: Read: Enabled"]
    Enabled = 1,
}
impl From<Pllready> for bool {
    #[inline(always)]
    fn from(variant: Pllready) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PLLREADY` reader - Write '1' to enable interrupt for event PLLREADY"]
pub type PllreadyR = crate::BitReader<Pllready>;
impl PllreadyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pllready {
        match self.bits {
            false => Pllready::Disabled,
            true => Pllready::Enabled,
        }
    }
    #[doc = "Read: Disabled"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Pllready::Disabled
    }
    #[doc = "Read: Enabled"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Pllready::Enabled
    }
}
#[doc = "Write '1' to enable interrupt for event PLLREADY\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PllreadyWO {
    #[doc = "1: Enable"]
    Set = 1,
}
impl From<PllreadyWO> for bool {
    #[inline(always)]
    fn from(variant: PllreadyWO) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PLLREADY` writer - Write '1' to enable interrupt for event PLLREADY"]
pub type PllreadyW<'a, REG> = crate::BitWriter1S<'a, REG, PllreadyWO>;
impl<'a, REG> PllreadyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(PllreadyWO::Set)
    }
}
#[doc = "Write '1' to enable interrupt for event RXADDRESS\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxaddress {
    #[doc = "0: Read: Disabled"]
    Disabled = 0,
    #[doc = "1: Read: Enabled"]
    Enabled = 1,
}
impl From<Rxaddress> for bool {
    #[inline(always)]
    fn from(variant: Rxaddress) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXADDRESS` reader - Write '1' to enable interrupt for event RXADDRESS"]
pub type RxaddressR = crate::BitReader<Rxaddress>;
impl RxaddressR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxaddress {
        match self.bits {
            false => Rxaddress::Disabled,
            true => Rxaddress::Enabled,
        }
    }
    #[doc = "Read: Disabled"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Rxaddress::Disabled
    }
    #[doc = "Read: Enabled"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Rxaddress::Enabled
    }
}
#[doc = "Write '1' to enable interrupt for event RXADDRESS\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RxaddressWO {
    #[doc = "1: Enable"]
    Set = 1,
}
impl From<RxaddressWO> for bool {
    #[inline(always)]
    fn from(variant: RxaddressWO) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXADDRESS` writer - Write '1' to enable interrupt for event RXADDRESS"]
pub type RxaddressW<'a, REG> = crate::BitWriter1S<'a, REG, RxaddressWO>;
impl<'a, REG> RxaddressW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(RxaddressWO::Set)
    }
}
#[doc = "Write '1' to enable interrupt for event AUXDATADMAEND\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Auxdatadmaend {
    #[doc = "0: Read: Disabled"]
    Disabled = 0,
    #[doc = "1: Read: Enabled"]
    Enabled = 1,
}
impl From<Auxdatadmaend> for bool {
    #[inline(always)]
    fn from(variant: Auxdatadmaend) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AUXDATADMAEND` reader - Write '1' to enable interrupt for event AUXDATADMAEND"]
pub type AuxdatadmaendR = crate::BitReader<Auxdatadmaend>;
impl AuxdatadmaendR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Auxdatadmaend {
        match self.bits {
            false => Auxdatadmaend::Disabled,
            true => Auxdatadmaend::Enabled,
        }
    }
    #[doc = "Read: Disabled"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Auxdatadmaend::Disabled
    }
    #[doc = "Read: Enabled"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Auxdatadmaend::Enabled
    }
}
#[doc = "Write '1' to enable interrupt for event AUXDATADMAEND\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuxdatadmaendWO {
    #[doc = "1: Enable"]
    Set = 1,
}
impl From<AuxdatadmaendWO> for bool {
    #[inline(always)]
    fn from(variant: AuxdatadmaendWO) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AUXDATADMAEND` writer - Write '1' to enable interrupt for event AUXDATADMAEND"]
pub type AuxdatadmaendW<'a, REG> = crate::BitWriter1S<'a, REG, AuxdatadmaendWO>;
impl<'a, REG> AuxdatadmaendW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(AuxdatadmaendWO::Set)
    }
}
#[doc = "Write '1' to enable interrupt for event CSTONESEND\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cstonesend {
    #[doc = "0: Read: Disabled"]
    Disabled = 0,
    #[doc = "1: Read: Enabled"]
    Enabled = 1,
}
impl From<Cstonesend> for bool {
    #[inline(always)]
    fn from(variant: Cstonesend) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CSTONESEND` reader - Write '1' to enable interrupt for event CSTONESEND"]
pub type CstonesendR = crate::BitReader<Cstonesend>;
impl CstonesendR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cstonesend {
        match self.bits {
            false => Cstonesend::Disabled,
            true => Cstonesend::Enabled,
        }
    }
    #[doc = "Read: Disabled"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Cstonesend::Disabled
    }
    #[doc = "Read: Enabled"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == Cstonesend::Enabled
    }
}
#[doc = "Write '1' to enable interrupt for event CSTONESEND\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CstonesendWO {
    #[doc = "1: Enable"]
    Set = 1,
}
impl From<CstonesendWO> for bool {
    #[inline(always)]
    fn from(variant: CstonesendWO) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CSTONESEND` writer - Write '1' to enable interrupt for event CSTONESEND"]
pub type CstonesendW<'a, REG> = crate::BitWriter1S<'a, REG, CstonesendWO>;
impl<'a, REG> CstonesendW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(CstonesendWO::Set)
    }
}
impl R {
    #[doc = "Bit 12 - Write '1' to enable interrupt for event PLLREADY"]
    #[inline(always)]
    pub fn pllready(&self) -> PllreadyR {
        PllreadyR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 15 - Write '1' to enable interrupt for event RXADDRESS"]
    #[inline(always)]
    pub fn rxaddress(&self) -> RxaddressR {
        RxaddressR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Write '1' to enable interrupt for event AUXDATADMAEND"]
    #[inline(always)]
    pub fn auxdatadmaend(&self) -> AuxdatadmaendR {
        AuxdatadmaendR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 18 - Write '1' to enable interrupt for event CSTONESEND"]
    #[inline(always)]
    pub fn cstonesend(&self) -> CstonesendR {
        CstonesendR::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 12 - Write '1' to enable interrupt for event PLLREADY"]
    #[inline(always)]
    pub fn pllready(&mut self) -> PllreadyW<'_, Intenset01Spec> {
        PllreadyW::new(self, 12)
    }
    #[doc = "Bit 15 - Write '1' to enable interrupt for event RXADDRESS"]
    #[inline(always)]
    pub fn rxaddress(&mut self) -> RxaddressW<'_, Intenset01Spec> {
        RxaddressW::new(self, 15)
    }
    #[doc = "Bit 16 - Write '1' to enable interrupt for event AUXDATADMAEND"]
    #[inline(always)]
    pub fn auxdatadmaend(&mut self) -> AuxdatadmaendW<'_, Intenset01Spec> {
        AuxdatadmaendW::new(self, 16)
    }
    #[doc = "Bit 18 - Write '1' to enable interrupt for event CSTONESEND"]
    #[inline(always)]
    pub fn cstonesend(&mut self) -> CstonesendW<'_, Intenset01Spec> {
        CstonesendW::new(self, 18)
    }
}
#[doc = "Enable interrupt\n\nYou can [`read`](crate::Reg::read) this register and get [`intenset01::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intenset01::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Intenset01Spec;
impl crate::RegisterSpec for Intenset01Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intenset01::R`](R) reader structure"]
impl crate::Readable for Intenset01Spec {}
#[doc = "`write(|w| ..)` method takes [`intenset01::W`](W) writer structure"]
impl crate::Writable for Intenset01Spec {
    type Safety = crate::Unsafe;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x0005_9000;
}
#[doc = "`reset()` method sets INTENSET01 to value 0"]
impl crate::Resettable for Intenset01Spec {}
