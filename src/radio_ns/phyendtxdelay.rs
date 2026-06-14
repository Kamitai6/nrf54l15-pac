#[doc = "Register `PHYENDTXDELAY` reader"]
pub type R = crate::R<PhyendtxdelaySpec>;
#[doc = "Register `PHYENDTXDELAY` writer"]
pub type W = crate::W<PhyendtxdelaySpec>;
#[doc = "Field `RATE4M` reader - For modes with 4 Mbps on-air bit rate, unit is 2 bit periods (Nrf_4Mbit0_5 and Nrf_4Mbit0_25 modes)"]
pub type Rate4mR = crate::FieldReader;
#[doc = "Field `RATE4M` writer - For modes with 4 Mbps on-air bit rate, unit is 2 bit periods (Nrf_4Mbit0_5 and Nrf_4Mbit0_25 modes)"]
pub type Rate4mW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `RATE2M` reader - For modes with 2 Mbps on-air bit rate, unit is 1 bit period (Nrf_2Mbit, Ble_2Mbit, and Ieee802154_250Kbit modes)"]
pub type Rate2mR = crate::FieldReader;
#[doc = "Field `RATE2M` writer - For modes with 2 Mbps on-air bit rate, unit is 1 bit period (Nrf_2Mbit, Ble_2Mbit, and Ieee802154_250Kbit modes)"]
pub type Rate2mW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `RATE1M` reader - For modes with 1 Mbps on-air bit rate, unit is 1/2 bit period (Nrf_1Mbit and Ble_1Mbit modes) Also used for Coded phy (Ble_LR125Kbit and Ble_LR500Kbit modes)"]
pub type Rate1mR = crate::FieldReader;
#[doc = "Field `RATE1M` writer - For modes with 1 Mbps on-air bit rate, unit is 1/2 bit period (Nrf_1Mbit and Ble_1Mbit modes) Also used for Coded phy (Ble_LR125Kbit and Ble_LR500Kbit modes)"]
pub type Rate1mW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `RATE250K` reader - For modes with 250 kbps on-air bit rate, unit is 1/8 bit period (Nrf_250Kbit mode)"]
pub type Rate250kR = crate::FieldReader;
#[doc = "Field `RATE250K` writer - For modes with 250 kbps on-air bit rate, unit is 1/8 bit period (Nrf_250Kbit mode)"]
pub type Rate250kW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:2 - For modes with 4 Mbps on-air bit rate, unit is 2 bit periods (Nrf_4Mbit0_5 and Nrf_4Mbit0_25 modes)"]
    #[inline(always)]
    pub fn rate4m(&self) -> Rate4mR {
        Rate4mR::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:6 - For modes with 2 Mbps on-air bit rate, unit is 1 bit period (Nrf_2Mbit, Ble_2Mbit, and Ieee802154_250Kbit modes)"]
    #[inline(always)]
    pub fn rate2m(&self) -> Rate2mR {
        Rate2mR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 8:10 - For modes with 1 Mbps on-air bit rate, unit is 1/2 bit period (Nrf_1Mbit and Ble_1Mbit modes) Also used for Coded phy (Ble_LR125Kbit and Ble_LR500Kbit modes)"]
    #[inline(always)]
    pub fn rate1m(&self) -> Rate1mR {
        Rate1mR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 12:14 - For modes with 250 kbps on-air bit rate, unit is 1/8 bit period (Nrf_250Kbit mode)"]
    #[inline(always)]
    pub fn rate250k(&self) -> Rate250kR {
        Rate250kR::new(((self.bits >> 12) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - For modes with 4 Mbps on-air bit rate, unit is 2 bit periods (Nrf_4Mbit0_5 and Nrf_4Mbit0_25 modes)"]
    #[inline(always)]
    pub fn rate4m(&mut self) -> Rate4mW<'_, PhyendtxdelaySpec> {
        Rate4mW::new(self, 0)
    }
    #[doc = "Bits 4:6 - For modes with 2 Mbps on-air bit rate, unit is 1 bit period (Nrf_2Mbit, Ble_2Mbit, and Ieee802154_250Kbit modes)"]
    #[inline(always)]
    pub fn rate2m(&mut self) -> Rate2mW<'_, PhyendtxdelaySpec> {
        Rate2mW::new(self, 4)
    }
    #[doc = "Bits 8:10 - For modes with 1 Mbps on-air bit rate, unit is 1/2 bit period (Nrf_1Mbit and Ble_1Mbit modes) Also used for Coded phy (Ble_LR125Kbit and Ble_LR500Kbit modes)"]
    #[inline(always)]
    pub fn rate1m(&mut self) -> Rate1mW<'_, PhyendtxdelaySpec> {
        Rate1mW::new(self, 8)
    }
    #[doc = "Bits 12:14 - For modes with 250 kbps on-air bit rate, unit is 1/8 bit period (Nrf_250Kbit mode)"]
    #[inline(always)]
    pub fn rate250k(&mut self) -> Rate250kW<'_, PhyendtxdelaySpec> {
        Rate250kW::new(self, 12)
    }
}
#[doc = "Configurable delay of PHYEND event for TX\n\nYou can [`read`](crate::Reg::read) this register and get [`phyendtxdelay::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`phyendtxdelay::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PhyendtxdelaySpec;
impl crate::RegisterSpec for PhyendtxdelaySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`phyendtxdelay::R`](R) reader structure"]
impl crate::Readable for PhyendtxdelaySpec {}
#[doc = "`write(|w| ..)` method takes [`phyendtxdelay::W`](W) writer structure"]
impl crate::Writable for PhyendtxdelaySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PHYENDTXDELAY to value 0x0421"]
impl crate::Resettable for PhyendtxdelaySpec {
    const RESET_VALUE: u32 = 0x0421;
}
