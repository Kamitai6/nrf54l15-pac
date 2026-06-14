#[doc = "Register `FREQFINETUNE` reader"]
pub type R = crate::R<FreqfinetuneSpec>;
#[doc = "Register `FREQFINETUNE` writer"]
pub type W = crate::W<FreqfinetuneSpec>;
#[doc = "Field `FREQFINETUNE` reader - Twos-complement number for fine-tuning the frequency. The step size is 488.28125 Hz, giving a range from -1 MHz to (one step short of) +1 MHz."]
pub type FreqfinetuneR = crate::FieldReader<u16>;
#[doc = "Field `FREQFINETUNE` writer - Twos-complement number for fine-tuning the frequency. The step size is 488.28125 Hz, giving a range from -1 MHz to (one step short of) +1 MHz."]
pub type FreqfinetuneW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bits 0:12 - Twos-complement number for fine-tuning the frequency. The step size is 488.28125 Hz, giving a range from -1 MHz to (one step short of) +1 MHz."]
    #[inline(always)]
    pub fn freqfinetune(&self) -> FreqfinetuneR {
        FreqfinetuneR::new((self.bits & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:12 - Twos-complement number for fine-tuning the frequency. The step size is 488.28125 Hz, giving a range from -1 MHz to (one step short of) +1 MHz."]
    #[inline(always)]
    pub fn freqfinetune(&mut self) -> FreqfinetuneW<'_, FreqfinetuneSpec> {
        FreqfinetuneW::new(self, 0)
    }
}
#[doc = "Fine tuning of the RF frequency\n\nYou can [`read`](crate::Reg::read) this register and get [`freqfinetune::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`freqfinetune::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FreqfinetuneSpec;
impl crate::RegisterSpec for FreqfinetuneSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`freqfinetune::R`](R) reader structure"]
impl crate::Readable for FreqfinetuneSpec {}
#[doc = "`write(|w| ..)` method takes [`freqfinetune::W`](W) writer structure"]
impl crate::Writable for FreqfinetuneSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FREQFINETUNE to value 0"]
impl crate::Resettable for FreqfinetuneSpec {}
