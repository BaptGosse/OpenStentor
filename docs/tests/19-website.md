# Epic 19: Website and test results page

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E19-01 | static | `bun run check` in `site/` | no error, no warning | to run |
| E19-02 | static | `actionlint .github/workflows/tests.yml .github/workflows/pages.yml` | no error | to run |
| E19-03 | static | every `uses:` in tests.yml and pages.yml | a 40-character commit SHA followed by its version | to run |
| E19-04 | static | `bun test` in `site/` | all pass | to run |
| E19-05 | static | break a table row of the test book, then `bun run book` in `site/` | stops with the file, the line and the reason | to run |
| E19-06 | e2e | start the Tests workflow by hand, twice | each run adds one file to the `test-results` branch, then Pages publishes it: two campaigns are listed | to run |
| E19-07 | e2e | start Pages with `Take the screenshots` made to fail | the site is deployed with the previous screenshots and a warning | to run |
| E19-08 | e2e | home page with the keyboard only: record, fader, listen, mute, pad, bank | every control is reached, has a visible focus and changes the desk | to run |
| E19-09 | e2e | every page without JavaScript, at 390 and 1440 px, light and dark | all text readable, nothing cut, no horizontal scroll of the page | to run |
| E19-10 | e2e | network log of every page | no request outside the site | to run |
