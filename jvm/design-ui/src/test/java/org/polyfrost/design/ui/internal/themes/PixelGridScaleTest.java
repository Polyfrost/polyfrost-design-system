/*
 * This file is part of OneConfig.
 * OneConfig - Next Generation Config Library for Minecraft: Java Edition
 * Copyright (C) 2021~2026 Polyfrost.
 *   <https://polyfrost.org> <https://github.com/Polyfrost/>
 *
 * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.
 *
 *   OneConfig is licensed under the terms of version 3 of the GNU Lesser
 * General Public License as published by the Free Software Foundation, AND
 * under the Additional Terms Applicable to OneConfig, as published by Polyfrost,
 * either version 1.0 of the Additional Terms, or (at your option) any later
 * version.
 *
 *   This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
 * Lesser General Public License for more details.
 *
 *   You should have received a copy of the GNU Lesser General Public
 * License.  If not, see <https://www.gnu.org/licenses/>. You should
 * have also received a copy of the Additional Terms Applicable
 * to OneConfig, as published by Polyfrost. If not, see
 * <https://polyfrost.org/legal/oneconfig/additional-terms>
 */

package org.polyfrost.design.ui.internal.themes;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

class PixelGridScaleTest {
    private static final float ANCHOR_PX = 14f;

    private static final float FIT_8K = 4.9678f;

    private static final float FIT_4K = 2.4839f;

    private static final float FIT_1440P = 1.6564f;

    private static final float FIT_1080P = 1.2423f;

    private static final float FIT_720P = 0.8929f;

    private static final float FIT_480P = 0.5526f;

    @Test
    void growsIntoWhateverSpareRoomTheWindowHas() {
        assertEquals(20f / ANCHOR_PX, ProviderKt.snapScaleToPixelGrid(ANCHOR_PX, FIT_1440P), 1e-4f);
    }

    @Test
    void anEightKScreenKeepsOnGrowing() {
        assertEquals(65f / ANCHOR_PX, ProviderKt.snapScaleToPixelGrid(ANCHOR_PX, FIT_8K), 1e-4f);
    }

    @Test
    void aFourKScreenGrowsToThreePixelsPerGlyphPixel() {
        assertEquals(30f / ANCHOR_PX, ProviderKt.snapScaleToPixelGrid(ANCHOR_PX, FIT_4K), 1e-4f);
    }

    @Test
    void takesTheLargestStepA1080pWindowHasRoomFor() {
        assertEquals(15f / ANCHOR_PX, ProviderKt.snapScaleToPixelGrid(ANCHOR_PX, FIT_1080P), 1e-4f);
    }

    @Test
    void anAlreadySnappedAnchorWithNoRoomToGrowIsLeftWhereItIs() {
        assertEquals(1f, ProviderKt.snapScaleToPixelGrid(20f, 1f), 1e-4f);
    }

    @Test
    void aRequestBiggerThanTheGrownEmKeepsItsOwnSize() {
        assertEquals(1f, ProviderKt.snapScaleToPixelGrid(38f, 1f), 1e-4f);
    }

    @Test
    void shrinksOntoTheGridWhenTheRequestSitsJustAboveAStep() {
        assertEquals(0.8282f, ProviderKt.snapScaleToPixelGrid(21f, 0.8282f), 1e-4f);
    }

    @Test
    void aGridStepThatWouldOverflowTheWindowFallsBackToTheRoomThereIs() {
        assertEquals(FIT_720P, ProviderKt.snapScaleToPixelGrid(ANCHOR_PX, FIT_720P), 1e-4f);
    }

    @Test
    void theOnePixelPerGlyphPixelFloorYieldsToAWindowWithNoRoomForIt() {
        assertEquals(0.5f, ProviderKt.snapScaleToPixelGrid(6f, 0.5f), 1e-4f);
    }

    @Test
    void minecraftsSmallestWindowStillLeavesItsMargin() {
        assertEquals(1f, ProviderKt.snapScaleToPixelGrid(7.7355f, 1f), 1e-4f);
    }

    @Test
    void aChosenScaleRoundsToTheNearestGridStepEvenPastTheWindow() {
        assertEquals(15f / 16.5f, ProviderKt.snapScaleToNearestStep(16.5f, 1f), 1e-4f);
        assertEquals(25f / 23f, ProviderKt.snapScaleToNearestStep(23f, 1f), 1e-4f);
        assertEquals(10f / 6f, ProviderKt.snapScaleToNearestStep(6f, 1f), 1e-4f);
    }

    @Test
    void aDegenerateAnchorIsLeftAlone() {
        assertEquals(1f, ProviderKt.snapScaleToPixelGrid(0f, 2f), 1e-4f);
    }

    @Test
    void everyThemeIsTheSameSizeAtOneHundredPercent() {
        float minecraft = ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_1440P, 100f, 0, true);
        float other = ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_1440P, 100f, 0, false);
        assertEquals(20f / ANCHOR_PX, minecraft, 1e-4f);
        assertEquals(minecraft, other, 1e-4f);
    }

    @Test
    void aThemeWithoutPixelFontsStillScalesByThePercent() {
        assertEquals(20f / ANCHOR_PX * 1.03f, ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_1440P, 103f, 0, false), 1e-4f);
    }

    @Test
    void theMinecraftThemeStillRoundsTheChosenPercentToTheGrid() {
        assertEquals(25f / ANCHOR_PX, ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_1440P, 120f, 0, true), 1e-4f);
    }

    @Test
    void pixelGridNeverKeepsTheExactWindowFit() {
        assertEquals(FIT_1440P, ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_1440P, 100f, 2, true), 1e-4f);
        assertEquals(FIT_1440P * 1.2f, ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_1440P, 120f, 2, true), 1e-4f);
    }

    @Test
    void pixelGridAlwaysRoundsTheChosenPercentForEveryTheme() {
        assertEquals(25f / ANCHOR_PX, ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_1440P, 120f, 1, false), 1e-4f);
    }

    @Test
    void aWindowTooSmallForTheGridScalesSmoothlyUntilTheFirstStepFits() {
        for (int mode = 0; mode <= 1; mode++) {
            boolean minecraft = mode == 0;
            assertEquals(FIT_480P, ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_480P, 100f, mode, minecraft), 1e-4f);
            assertEquals(FIT_480P * 0.95f, ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_480P, 95f, mode, minecraft), 1e-4f);
            assertEquals(FIT_480P * 1.05f, ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_480P, 105f, mode, minecraft), 1e-4f);
            assertEquals(15f / ANCHOR_PX, ProviderKt.pixelGridUiScale(ANCHOR_PX, FIT_480P, 200f, mode, minecraft), 1e-4f);
        }
    }

    @Test
    void aLowerPercentIsNeverBiggerAtAnyWindowSize() {
        for (float anchor : new float[]{7f, ANCHOR_PX, 21f, 28f}) {
            for (int fit = 20; fit <= 500; fit++) {
                float headroom = fit / 100f;
                float previous = 0f;
                for (float percent = 50f; percent <= 200f; percent += 0.25f) {
                    float scale = ProviderKt.pixelGridUiScale(anchor, headroom, percent, 1, false);
                    assertTrue(scale >= previous, "anchor " + anchor + ", headroom " + headroom + ", " + percent + "%");
                    previous = scale;
                }
            }
        }
    }
}
