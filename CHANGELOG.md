# Changes

## Next version

- Ordered ratings made of words: the program asks you to check the order of the categories, and calculates once you say it
  is right. Before, it used alphabetical order and did not say that this needed checking. Numbers need no check.
- Codes that differ only in capital letters or extra spaces ("Cost" and "cost") are pointed out in the setup panel, and one
  tick box counts them as the same code. Your file is not changed.
- On the Rounds page, the buttons beside each round stay in view in a narrow window.
- A project with a round that joins such codes opens in this version and later ones only.

## 0.2.0

- Agreement on where coders start and stop a passage, for coders who marked their own passages in whole documents: on the
  passages and their codes together, on what was marked, on the codes where two coders marked the same words, and on each
  code by itself. It reads PrismQDA's exports and any file with a row for each passage.
- The results list every stretch where coders differ, with its words. The check can be kept in a project and reported.
- A version for Macs with Apple silicon, macOS 13 or later.
- A project with such a check opens in this version and later ones only.

## 0.1.0

The first version.

- Percent agreement, Cohen's, weighted and Fleiss' kappa, Scott's pi, Krippendorff's alpha, Gwet's AC1 and AC2, the
  intraclass correlations, and alpha for units that carry several codes, each with a confidence interval.
- A test of whether agreement is above a minimum you set.
- Disagreements to settle, confusion matrices, the reliability of each code, coder drift, and a plan for how much to
  double-code.
- Projects that keep every round, and reports in Word, PDF, web, CSV and JSON.
- Data from CSV and Excel files, from PrismQDA and from PrismStatistics.
