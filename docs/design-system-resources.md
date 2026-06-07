# Design System Resources

## Topcoder Design System (v1 - June 2026)

### Official Resources
- **Design System Documentation:** [Check Topcoder official docs]
- **Icon Library:** Material Design Icons (https://fonts.google.com/icons)
- **Font Files:**
  - Figtree: https://fonts.google.com/specimen/Figtree
  - Nunito Sans: https://fonts.google.com/specimen/Nunito+Sans

---

## Color Palette (Material Design Foundation)

### Primary Colors
| Name | Value | Usage |
|------|-------|-------|
| Primary Blue | #1976D2 | Primary buttons, active states |
| Secondary Teal | #00897B | Secondary actions, accents |
| Success Green | #388E3C | Success states, badges |
| Error Red | #D32F2F | Error states, alerts |
| Warning Orange | #F57C00 | Warning states, alerts |
| Info Cyan | #0288D1 | Information states |

### Neutral Colors
| Name | Value | Usage |
|------|-------|-------|
| Gray 50 | #FAFAFA | Lightest backgrounds |
| Gray 100 | #F5F5F5 | Light backgrounds |
| Gray 300 | #E0E0E0 | Borders, dividers |
| Gray 500 | #9E9E9E | Secondary text |
| Gray 700 | #616161 | Primary text |
| Gray 900 | #212121 | Dark text, headings |

---

## Typography

### Fonts
- **Headers (h1-h6):** Figtree (Light 300, Regular 400, Medium 500, Bold 700)
- **Body & UI:** Nunito Sans (Light 300, Regular 400, Medium 500, Bold 700)

### Type Scale
| Level | Size | Weight | Font | Line Height |
|-------|------|--------|------|-------------|
| h1 | 48px | Bold (700) | Figtree | 1.3 |
| h2 | 32px | Bold (700) | Figtree | 1.3 |
| h3 | 24px | Medium (500) | Figtree | 1.3 |
| h4 | 20px | Medium (500) | Figtree | 1.3 |
| body-lg | 18px | Regular (400) | Nunito Sans | 1.5 |
| body | 16px | Regular (400) | Nunito Sans | 1.5 |
| body-sm | 14px | Regular (400) | Nunito Sans | 1.5 |
| caption | 12px | Regular (400) | Nunito Sans | 1.5 |

---

## Spacing System (8px Grid)

| Scale | Pixels | Usage |
|-------|--------|-------|
| xs | 4px | Micro adjustments |
| sm | 8px | Tight spacing |
| md | 16px | Default spacing |
| lg | 24px | Section spacing |
| xl | 32px | Large spacing |
| 2xl | 48px | Extra large spacing |

---

## Component Standards

### Buttons
- **Primary:** Blue (#1976D2) background, white text
- **Secondary:** Blue border, blue text, white background
- **Tertiary:** No background, blue text
- **Danger:** Red (#D32F2F) background, white text
- **Disabled:** Gray (#E0E0E0) background, gray text
- **Border Radius:** 4px
- **Padding:** 12px 24px (standard)

### Cards
- **Border Radius:** 8px
- **Padding:** 16px or 24px
- **Shadows:**
  - Elevation 1: `0 1px 3px rgba(0,0,0,0.12)`
  - Elevation 4: `0 4px 6px rgba(0,0,0,0.16)`
  - Elevation 8: `0 8px 16px rgba(0,0,0,0.20)`

### Input Fields
- **Border:** 1px solid #E0E0E0
- **Focus Border:** 1px solid #1976D2
- **Border Radius:** 4px
- **Padding:** 12px 16px
- **Font:** Nunito Sans, 16px

### Badges/Chips
- **Padding:** 4px 12px (small) or 8px 16px (medium)
- **Border Radius:** 16px (pill shape)
- **Font Size:** 12px or 14px

### Icons
- **Source:** Material Design Icons only
- **Sizes:** 16px, 20px, 24px, 32px (multiples of 4)
- **Color:** Inherit from parent (usually gray-700 or primary-blue)

---

## Material Design Icons to Use

### Navigation
- arrow_back
- menu
- close
- search
- home

### Status & Feedback
- check_circle
- error
- warning
- info
- help

### Common Actions
- add
- edit
- delete
- download
- upload
- share

### Special (Opportunity Types)
- target (Challenge)
- task_alt (Task)
- business (Engagement)
- visibility (Review)
- star (Copilot)

[See full icon list in assets/icons/icons-list.md]

---

## Contrast & Accessibility

### WCAG AA Compliance
- All text must have 4.5:1 contrast ratio (normal text)
- All UI components must have 3:1 contrast ratio (graphics)

### Color Combinations to Avoid
- ❌ Gray text on white (too light)
- ❌ Light blue on white (too light)
- ✅ Blue on white (4.5:1 ratio)
- ✅ Gray 700 on white (5:1 ratio)

---

## References
- Material Design: https://material.io
- Color Contrast Checker: https://webaim.org/resources/contrastchecker/
- Typography Guide: https://material.io/design/typography
