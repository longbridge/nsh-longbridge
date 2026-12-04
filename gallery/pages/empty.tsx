// The Empty page: an empty list, the media's two looks, the common uses
// (no results, a first run, a missing permission, offline), the bordered
// and filled forms by class, one inside a card, a scoped dense one.

import { Text, View } from "nsh";
import {
  Avatar,
  AvatarGroup,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  Icon,
  ThemeScope,
} from "nsh-longbridge";
import { CloudOff, Inbox, Lock } from "nsh-icon-lucide";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { Glyph } from "../ui/icons";
import { TokensSection } from "../ui/tokens";

const team = ["Sofia Davis", "Jackson Lee", "Isabella Nguyen"];

export function EmptyPage() {
  return (
    <Page
      eyebrow="Components"
      title="Empty"
      description="An empty state: what is missing and what to do about it, centered in the room it fills. A media, a title, a description and actions; not interactive."
    >
      <Demo hero class="items-stretch">
        <Empty>
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Icon name="archive" />
            </EmptyMedia>
            <EmptyTitle>
              <Text>No projects yet</Text>
            </EmptyTitle>
            <EmptyDescription>
              <Text>You haven't created any projects yet. Get started by creating your first project.</Text>
            </EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <View class="flex-row gap-2">
              <Button icon="plus">
                <Text>Create project</Text>
              </Button>
              <Button variant="outline">
                <Text>Import project</Text>
              </Button>
            </View>
            <Button variant="link" size="sm">
              <Text>Learn more</Text>
            </Button>
          </EmptyContent>
        </Empty>
      </Demo>

      <Section title="Media" description="variant icon draws an icon in a tinted square; default places its content as it is: avatars, an image, an icon at its own size. Decorative either way: the title says what is missing.">
        <Demos>
          <Demo label='variant="icon"' class="items-stretch">
            <Empty>
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <Glyph icon={Inbox} size={24} />
                </EmptyMedia>
                <EmptyTitle>
                  <Text>Inbox zero</Text>
                </EmptyTitle>
                <EmptyDescription>
                  <Text>New messages show up here.</Text>
                </EmptyDescription>
              </EmptyHeader>
            </Empty>
          </Demo>
          <Demo label='variant="default"' class="items-stretch">
            <Empty>
              <EmptyHeader>
                <EmptyMedia>
                  <AvatarGroup size="lg" accessibilityLabel="Team">
                    {team.map((name) => (
                      <Avatar name={name} />
                    ))}
                  </AvatarGroup>
                </EmptyMedia>
                <EmptyTitle>
                  <Text>No one is here yet</Text>
                </EmptyTitle>
                <EmptyDescription>
                  <Text>Invite your team to work on this project together.</Text>
                </EmptyDescription>
              </EmptyHeader>
              <EmptyContent>
                <Button size="sm" variant="outline" icon="plus">
                  <Text>Invite members</Text>
                </Button>
              </EmptyContent>
            </Empty>
          </Demo>
        </Demos>
      </Section>

      <Section title="Uses" description="A search with no results, a first run, a missing permission, no connection. The words say what is missing; the content offers the next step.">
        <Demos>
          <Demo label="No results" class="items-stretch">
            <Empty>
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <Icon name="search" />
                </EmptyMedia>
                <EmptyTitle>
                  <Text>No results for “acme”</Text>
                </EmptyTitle>
                <EmptyDescription>
                  <Text>Check the spelling or try another search term.</Text>
                </EmptyDescription>
              </EmptyHeader>
              <EmptyContent>
                <Button size="sm" variant="outline">
                  <Text>Clear filters</Text>
                </Button>
              </EmptyContent>
            </Empty>
          </Demo>
          <Demo label="First run" class="items-stretch">
            <Empty>
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <Icon name="layout-dashboard" />
                </EmptyMedia>
                <EmptyTitle>
                  <Text>Build your first dashboard</Text>
                </EmptyTitle>
                <EmptyDescription>
                  <Text>Dashboards gather the charts you check every day in one place.</Text>
                </EmptyDescription>
              </EmptyHeader>
              <EmptyContent>
                <Button size="sm" icon="plus">
                  <Text>Create dashboard</Text>
                </Button>
              </EmptyContent>
            </Empty>
          </Demo>
        </Demos>
        <Demos>
          <Demo label="Missing permission" class="items-stretch">
            <Empty>
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <Glyph icon={Lock} size={24} />
                </EmptyMedia>
                <EmptyTitle>
                  <Text>You don't have access</Text>
                </EmptyTitle>
                <EmptyDescription>
                  <Text>Ask an owner of this project to share it with you.</Text>
                </EmptyDescription>
              </EmptyHeader>
              <EmptyContent>
                <Button size="sm" variant="outline">
                  <Text>Request access</Text>
                </Button>
              </EmptyContent>
            </Empty>
          </Demo>
          <Demo label="Offline" class="items-stretch">
            <Empty>
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <Glyph icon={CloudOff} size={24} />
                </EmptyMedia>
                <EmptyTitle>
                  <Text>You're offline</Text>
                </EmptyTitle>
                <EmptyDescription>
                  <Text>Reconnect to see the latest activity.</Text>
                </EmptyDescription>
              </EmptyHeader>
              <EmptyContent>
                <Button size="sm" variant="ghost">
                  <Text>Try again</Text>
                </Button>
              </EmptyContent>
            </Empty>
          </Demo>
        </Demos>
      </Section>

      <Section title="Bordered and filled" description="No variant: the edge is already dashed and 0 wide, so class border draws a dashed box, border-solid a solid one; a fill is a class too.">
        <Demos>
          <Demo label='class="border"' class="items-stretch">
            <Empty class="border">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <Icon name="download" />
                </EmptyMedia>
                <EmptyTitle>
                  <Text>Drop files here</Text>
                </EmptyTitle>
                <EmptyDescription>
                  <Text>Or choose them from your computer.</Text>
                </EmptyDescription>
              </EmptyHeader>
              <EmptyContent>
                <Button size="sm" variant="outline">
                  <Text>Choose files</Text>
                </Button>
              </EmptyContent>
            </Empty>
          </Demo>
          <Demo label='class="border border-solid bg-muted/50"' class="items-stretch">
            <Empty class="border border-solid bg-muted/50">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <Icon name="tag" />
                </EmptyMedia>
                <EmptyTitle>
                  <Text>No labels</Text>
                </EmptyTitle>
                <EmptyDescription>
                  <Text>Labels group issues across projects.</Text>
                </EmptyDescription>
              </EmptyHeader>
            </Empty>
          </Demo>
        </Demos>
      </Section>

      <Section title="In a card" description="It fills the card's content and keeps the card's text color.">
        <Demo>
          <Card class="w-full max-w-[420px]">
            <CardHeader>
              <CardTitle>
                <Text>Recent activity</Text>
              </CardTitle>
              <CardDescription>
                <Text>What happened in this workspace.</Text>
              </CardDescription>
            </CardHeader>
            <CardContent>
              <Empty class="p-6">
                <EmptyHeader>
                  <EmptyMedia variant="icon">
                    <Icon name="activity" />
                  </EmptyMedia>
                  <EmptyTitle>
                    <Text>Nothing yet</Text>
                  </EmptyTitle>
                  <EmptyDescription>
                    <Text>Activity shows up as your team works.</Text>
                  </EmptyDescription>
                </EmptyHeader>
              </Empty>
            </CardContent>
          </Card>
        </Demo>
      </Section>

      <Section title="Scoped tokens" description="No size: a denser empty state for a side panel is a few tokens in a ThemeScope around it.">
        <Demos>
          <Demo label="Default" class="items-stretch">
            <PanelEmpty />
          </Demo>
          <Demo label="empty-padding 8, empty-gap 16, empty-media-size 32, empty-media-icon-size 16, empty-title-font-size 14" class="items-stretch">
            <ThemeScope
              tokens={{
                "empty-padding": "8px",
                "empty-gap": "16px",
                "empty-media-size": "32px",
                "empty-media-icon-size": "16px",
                "empty-title-font-size": "14px",
              }}
            >
              <PanelEmpty />
            </ThemeScope>
          </Demo>
        </Demos>
      </Section>

      <TokensSection prefix="empty" component="Empty" note="Its text is foreground, or the color of the part it is in." />
    </Page>
  );
}

function PanelEmpty() {
  return (
    <Empty>
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Icon name="user" />
        </EmptyMedia>
        <EmptyTitle>
          <Text>No assignees</Text>
        </EmptyTitle>
        <EmptyDescription>
          <Text>Assign someone to track who owns this.</Text>
        </EmptyDescription>
      </EmptyHeader>
      <EmptyContent>
        <Button size="sm" variant="outline">
          <Text>Assign</Text>
        </Button>
      </EmptyContent>
    </Empty>
  );
}
