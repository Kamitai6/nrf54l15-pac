#[doc = "Register `EVENTS_PLLREADY` reader"]
pub type R = crate::R<EventsPllreadySpec>;
#[doc = "Register `EVENTS_PLLREADY` writer"]
pub type W = crate::W<EventsPllreadySpec>;
#[doc = "PLL has settled and RADIO is ready to be enabled in either TX or RX mode\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventsPllready {
    #[doc = "0: Event not generated"]
    NotGenerated = 0,
    #[doc = "1: Event generated"]
    Generated = 1,
}
impl From<EventsPllready> for bool {
    #[inline(always)]
    fn from(variant: EventsPllready) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVENTS_PLLREADY` reader - PLL has settled and RADIO is ready to be enabled in either TX or RX mode"]
pub type EventsPllreadyR = crate::BitReader<EventsPllready>;
impl EventsPllreadyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> EventsPllready {
        match self.bits {
            false => EventsPllready::NotGenerated,
            true => EventsPllready::Generated,
        }
    }
    #[doc = "Event not generated"]
    #[inline(always)]
    pub fn is_not_generated(&self) -> bool {
        *self == EventsPllready::NotGenerated
    }
    #[doc = "Event generated"]
    #[inline(always)]
    pub fn is_generated(&self) -> bool {
        *self == EventsPllready::Generated
    }
}
#[doc = "Field `EVENTS_PLLREADY` writer - PLL has settled and RADIO is ready to be enabled in either TX or RX mode"]
pub type EventsPllreadyW<'a, REG> = crate::BitWriter<'a, REG, EventsPllready>;
impl<'a, REG> EventsPllreadyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Event not generated"]
    #[inline(always)]
    pub fn not_generated(self) -> &'a mut crate::W<REG> {
        self.variant(EventsPllready::NotGenerated)
    }
    #[doc = "Event generated"]
    #[inline(always)]
    pub fn generated(self) -> &'a mut crate::W<REG> {
        self.variant(EventsPllready::Generated)
    }
}
impl R {
    #[doc = "Bit 0 - PLL has settled and RADIO is ready to be enabled in either TX or RX mode"]
    #[inline(always)]
    pub fn events_pllready(&self) -> EventsPllreadyR {
        EventsPllreadyR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - PLL has settled and RADIO is ready to be enabled in either TX or RX mode"]
    #[inline(always)]
    pub fn events_pllready(&mut self) -> EventsPllreadyW<'_, EventsPllreadySpec> {
        EventsPllreadyW::new(self, 0)
    }
}
#[doc = "PLL has settled and RADIO is ready to be enabled in either TX or RX mode\n\nYou can [`read`](crate::Reg::read) this register and get [`events_pllready::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`events_pllready::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EventsPllreadySpec;
impl crate::RegisterSpec for EventsPllreadySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`events_pllready::R`](R) reader structure"]
impl crate::Readable for EventsPllreadySpec {}
#[doc = "`write(|w| ..)` method takes [`events_pllready::W`](W) writer structure"]
impl crate::Writable for EventsPllreadySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EVENTS_PLLREADY to value 0"]
impl crate::Resettable for EventsPllreadySpec {}
