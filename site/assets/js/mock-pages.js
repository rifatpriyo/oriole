// The pages inside the drawn window: light sketches of what each service is
// for, with made-up people. They are not copies of any service's interface.

const initial = (name) => `<div class="aw-avatar" aria-hidden="true"><span>${name[0]}</span></div>`;

function chats({ people, talk }) {
  const row = ([name, text, time], i) => `
    <div class="aw-chat${i === 0 ? ' is-open' : ''}">
      ${initial(name)}
      <div>
        <div class="aw-chat-line"><p class="t-body t-strong t-cut">${name}</p><p class="t-small">${time}</p></div>
        <p class="t-small t-cut">${text}</p>
      </div>
    </div>`;
  const bubble = ([mine, text]) => `<div class="aw-bubble${mine ? ' is-mine' : ''}"><p class="t-body">${text}</p></div>`;
  const [open] = people[0];
  return `
    <div class="aw-side"><p class="t-title">Chats</p>${people.map(row).join('')}</div>
    <div class="aw-main">
      <div class="aw-head">${initial(open)}<p class="t-title">${open}</p></div>
      <div class="aw-talk">${talk.map(bubble).join('')}</div>
      <div class="aw-compose"><p class="t-small">Write a message</p></div>
    </div>`;
}

function stream({ place, channels, posts }) {
  const channel = (name, i) => `<div class="aw-channel${i === 0 ? ' is-open' : ''}"><p class="t-body t-cut">${name}</p></div>`;
  const post = ([name, time, text]) => `
    <div class="aw-post">
      ${initial(name)}
      <div>
        <div class="aw-post-by"><p class="t-body t-strong">${name}</p><p class="t-small">${time}</p></div>
        <p class="t-body">${text}</p>
      </div>
    </div>`;
  return `
    <div class="aw-side"><p class="t-title">${place}</p>${channels.map(channel).join('')}</div>
    <div class="aw-main">
      <div class="aw-head"><p class="t-title">${channels[0]}</p></div>
      <div class="aw-stream">${posts.map(post).join('')}</div>
      <div class="aw-compose"><p class="t-small">Write in ${channels[0]}</p></div>
    </div>`;
}

function mail({ letters }) {
  const letter = ([from, subject, text, time, unread]) => `
    <div class="aw-mail${unread ? ' is-unread' : ''}">
      <p class="t-body t-cut aw-mail-name">${from}</p>
      <p class="t-body t-cut aw-mail-text"><span class="aw-mail-name">${subject}</span> <span class="aw-mail-snippet">${text}</span></p>
      <p class="t-small">${time}</p>
    </div>`;
  return `<p class="t-title">Inbox</p><div>${letters.map(letter).join('')}</div>`;
}

function classes({ rooms, news }) {
  const room = ([name, group]) => `<div class="aw-class"><div><p class="t-title">${name}</p><p class="t-small">${group}</p></div></div>`;
  const item = ([text, from]) => `<div class="aw-news-item"><p class="t-body t-strong">${text}</p><p class="t-small">${from}</p></div>`;
  return `
    ${rooms.map(room).join('')}
    <div class="aw-news"><p class="t-title">Latest</p>${news.map(item).join('')}</div>`;
}

const PAGES = {
  discord: ['stream', stream, {
    place: 'Friday games',
    channels: ['game-night', 'general', 'music', 'photos'],
    posts: [
      ['Farhan', '19:02', 'Game night is moving to Thursday. Does that work?'],
      ['Lina', '19:04', 'Works for me. Same time?'],
      ['Tom', '19:11', 'Nine is better, I finish late on Thursdays'],
      ['Farhan', '19:12', 'Nine it is. I’ll bring the new map'],
    ],
  }],
  whatsapp: ['chats', chats, {
    people: [
      ['Ayesha', 'See you at seven then', '17:42'],
      ['Weekend hikers', 'Tom: I’ll bring the flask', '16:20'],
      ['Mateo', 'Found your umbrella', '15:08'],
      ['Priya', 'The photos came out well', '12:31'],
      ['Flat 4', 'Lina: the plumber comes at ten', '11:15'],
      ['Sofia', 'Thanks for the recipe', 'Sunday'],
    ],
    talk: [
      [false, 'Are we still on for dinner tonight?'],
      [true, 'Yes, I booked a table for four'],
      [false, 'Lovely. Priya is coming too'],
      [true, 'See you at seven then'],
    ],
  }],
  classroom: ['classes', classes, {
    rooms: [['Physics', 'Year 2, group B'], ['Design history', 'Tuesdays, 10:00']],
    news: [
      ['Lab report 3 due Friday 23:59', 'Physics'],
      ['New material: Week 7 slides', 'Design history'],
    ],
  }],
  slack: ['stream', stream, {
    place: 'Poster team',
    channels: ['autumn-fair', 'announcements', 'ideas', 'lunch'],
    posts: [
      ['Priya', '09:12', 'Two drafts of the poster are up. Which one do you like?'],
      ['Mateo', '09:20', 'The second. It reads better from across the street'],
      ['Sofia', '09:26', 'Same here. Could the date be bigger?'],
      ['Chen', '09:31', 'On it. New version after lunch'],
    ],
  }],
  teams: ['stream', stream, {
    place: 'Group project',
    channels: ['Presentation', 'General', 'Research', 'Meeting notes'],
    posts: [
      ['Sofia', '14:05', 'I put the outline in the shared folder'],
      ['Chen', '14:18', 'Thanks. I can take the first three slides'],
      ['Ayesha', '14:22', 'Then I’ll do the charts'],
      ['Sofia', '14:25', 'Good. Let’s practise on Wednesday at four'],
    ],
  }],
  gmail: ['mail', mail, {
    letters: [
      ['Lina', 'Train times for Saturday', 'The 9:40 gets us there before lunch', '10:24', true],
      ['City library', 'Your book is ready', 'Pick it up at the front desk by Friday', '09:50', true],
      ['Farhan', 'Re: the spare room', 'Of course, stay as long as you like', 'Mon'],
      ['Chen', 'Minutes from Monday', 'Short this time. Two things to decide', 'Mon'],
      ['Tom', 'Garden photos', 'The tomatoes finally did something', 'Sun'],
      ['Priya', 'Recipe, as promised', 'Less salt than it says, trust me', 'Sat'],
    ],
  }],
  outlook: ['mail', mail, {
    letters: [
      ['Mateo', 'Trail map for Sunday', 'Two routes. The long one has the lake', '11:02', true],
      ['Dental clinic', 'Your appointment', 'Tuesday at 15:30. Reply to change it', '08:40'],
      ['Sofia', 'Slides, second version', 'Shorter, and the charts are bigger', 'Mon'],
      ['Ayesha', 'Lunch next week?', 'Wednesday or Thursday both work', 'Mon'],
      ['Chess club', 'New room', 'We meet upstairs from now on', 'Sun'],
      ['Tom', 'Re: the ladder', 'Keep it until spring, no hurry', 'Fri'],
    ],
  }],
  telegram: ['chats', chats, {
    people: [
      ['Chen', 'The whole kitchen smells of it', '10:17'],
      ['Book club', 'Sofia: chapter nine by Sunday', '09:48'],
      ['Farhan', 'Landed. Getting a taxi', '08:05'],
      ['Running group', 'Mateo: rain, so we start at eight', 'Monday'],
      ['Ayesha', 'Good luck tomorrow', 'Monday'],
      ['Tom', 'Sent you the address', 'Sunday'],
    ],
    talk: [
      [false, 'Did the parcel arrive?'],
      [true, 'This morning, thank you'],
      [false, 'It’s the coffee from the corner shop'],
      [true, 'The whole kitchen smells of it'],
    ],
  }],
};

/** A new page for a service, by its id. */
export function createPage(service, name) {
  const [kind, draw, content] = PAGES[service];
  const page = document.createElement('div');
  page.className = `aw-page aw-page--${kind}`;
  page.dataset.service = service;
  page.innerHTML = `<p class="visually-hidden">An example page for ${name}, with made-up people.</p>${draw(content)}`;
  return page;
}
